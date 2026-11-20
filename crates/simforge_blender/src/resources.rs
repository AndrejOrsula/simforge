//! Versioned, data-only Blender resource operations.
//!
//! This extension deliberately accepts Blender datablock references and typed values only. It
//! never evaluates recipe-provided Python or command text.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts;
use std::fs::File;
use std::io::Read;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::{env, fmt, fs, result};

use crate::blender_generator;
use blr::blr_sys::PyObjectBase;
use blr::blr_sys::bpy::types::{
    DecimateModifier_decimate_type, Node, NodeGroupInput, NodeGroupOutput,
};
use blr::error::BlError;
use blr::prelude::DecimateModifierMethods;
use blr::pyo3::exceptions::{PyTypeError, PyValueError};
use blr::pyo3::types::{PyAnyMethods, PyBool};
use blr::pyo3::{Bound, IntoPyObject, Py, PyAny, PyResult, Python};
use blr::runtime::SessionAccess;
use blr::types::{
    DecimateModifier, GeometryNodeTree, Modifier_type, ModifierExt, NodeTree, NodesModifier,
    NodesModifierExt, Object, ObjectExt,
};
use blr::{BlendProject, BlenderSession};
use serde::{Deserialize, Serialize};
use simforge_core::{AssetRecipe, Error, Result, Seed};

/// Recipe extension key for the Blender operations schema.
pub const OPERATIONS_EXTENSION: &str = "blender:operations";
/// The only `blender:operations` schema version this reader accepts.
pub const OPERATIONS_SCHEMA_VERSION: u32 = 2;
const MAX_RESOURCE_BYTES: u64 = 1024 * 1024 * 1024;

/// A Blender resource file and its caller-declared external dependencies.
///
/// Paths are absolute or relative to the process working directory. `blake3` identifies the
/// resource file at `path`; it is 64 hexadecimal digits, compared without regard to hex case.
/// `dependencies` lists the resource's external files so generation can include them in the
/// declared input closure. The resource file is limited to 1 GiB; dependencies are bounded by
/// the engine's input limit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct BlendResource {
    /// Path to the Blender resource file.
    pub path: PathBuf,
    /// BLAKE3 digest of the resource file, encoded as 64 hexadecimal digits.
    pub blake3: String,
    /// External files required by this resource. Defaults to an empty list.
    #[serde(default)]
    pub dependencies: Vec<PathBuf>,
}

impl BlendResource {
    /// Creates a resource with no caller-declared external dependencies.
    ///
    /// This constructor does not validate the path or digest. Use [`validate`] to validate the
    /// resource as part of a recipe.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>, blake3: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            blake3: blake3.into(),
            dependencies: Vec::new(),
        }
    }
}

/// Versioned `blender:operations` extension data.
///
/// Schema version 2 accepts only the fields shown here; unknown fields and every other schema
/// version, including 1, are rejected. All maps default to empty when omitted. Resource and
/// dependency paths use the process working directory for relative paths.
///
/// Version 2 added named operation materials, the `request_seed` and `named_material` node
/// inputs, the `named` material source, and geometry node groups without a Geometry input.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct BlenderOperations {
    /// Extension schema version. The only supported value is `2`.
    pub schema_version: u32,
    /// Named Blender files referenced by operations. Defaults to an empty map.
    #[serde(default)]
    pub resources: BTreeMap<String, BlendResource>,
    /// Named materials shared by node inputs and object material sources. A shader-group entry
    /// creates a new material named after its key (Blender adds a numeric suffix if that name is
    /// taken); a library entry uses the appended material with its own datablock name. Each entry
    /// must be referenced at least once. Defaults to an empty map.
    #[serde(default)]
    pub materials: BTreeMap<String, MaterialSource>,
    /// Operations keyed by recipe object name. Defaults to an empty map.
    #[serde(default)]
    pub objects: BTreeMap<String, ObjectOperations>,
}

impl BlenderOperations {
    /// Creates operations using schema version 2 with no named materials.
    ///
    /// This constructor does not validate the operations. Use [`validate`] to validate them as
    /// part of a recipe.
    #[must_use]
    pub fn new(
        resources: BTreeMap<String, BlendResource>,
        objects: BTreeMap<String, ObjectOperations>,
    ) -> Self {
        Self {
            schema_version: OPERATIONS_SCHEMA_VERSION,
            resources,
            materials: BTreeMap::new(),
            objects,
        }
    }
}

/// Ordered Blender changes for one recipe object.
///
/// Modifier entries are applied in vector order. An optional material source is applied after
/// those modifiers and overrides the evaluated faces' material. Its `Default` and functional
/// record update construction are intentional for configuring partial object operations.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectOperations {
    /// Modifiers to append and apply in order. Defaults to an empty list.
    #[serde(default)]
    pub modifiers: Vec<ModifierSpec>,
    /// Optional material source applied after all listed modifiers.
    #[serde(default)]
    pub material: Option<MaterialSource>,
}

/// A supported Blender modifier operation.
///
/// The serialized `kind` is the snake-case variant name. Geometry node inputs use interface
/// socket identifiers where possible; a display name is accepted only when it is unique. A
/// geometry node group must expose Geometry as its first output socket. A group with a Geometry
/// input must expose it as its first input socket and modifies the object's geometry; a group
/// without one is a generator whose output replaces the object's geometry, so generator groups
/// are usually applied to an object with an empty mesh.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
#[non_exhaustive]
pub enum ModifierSpec {
    /// Add a geometry-nodes modifier using a group from a resource file.
    GeometryNodes {
        /// Key in [`BlenderOperations::resources`].
        resource: String,
        /// Geometry node group name in the resource file.
        group: String,
        /// Typed values keyed by node-group input identifier or unique display name.
        #[serde(default)]
        inputs: BTreeMap<String, NodeInput>,
    },
    /// Add Blender's triangulate modifier.
    Triangulate,
    /// Add a collapse decimation modifier.
    DecimateCollapse {
        /// Collapse ratio in the inclusive range `0.0..=1.0`.
        ratio: f64,
    },
    /// Add an unsubdivide decimation modifier.
    DecimateUnsubdivide {
        /// Positive number of unsubdivision iterations.
        iterations: u32,
    },
    /// Add a planar decimation modifier.
    DecimatePlanar {
        /// Planar dissolve angle in radians, in the inclusive range `0.0..=pi`.
        angle_limit: f64,
    },
}

/// A typed value for a Blender node-group input socket.
///
/// The value kind must match the Blender socket type. Integers accept integer sockets, floats
/// accept float sockets, vectors accept vector sockets, and colors, materials, objects, and
/// booleans require their matching socket types. A material names a recipe material, a named
/// material names an entry of [`BlenderOperations::materials`], and an object names a recipe
/// object. Seed values accept integer or float sockets and derive a repeatable value from the
/// request seed and `stream`: integer sockets receive a value in `0..=2^31-1`, float sockets a
/// value in `[0, 1)`. A request seed passes the generation request's seed unchanged to an
/// integer socket, which matches legacy Python seeding; generation fails before scene mutation
/// when that seed exceeds `2^31-1`, Blender's integer socket range.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
#[non_exhaustive]
pub enum NodeInput {
    /// Boolean value for a boolean socket.
    Boolean {
        /// Socket value.
        value: bool,
    },
    /// Signed integer value for an integer socket, within the signed 32-bit range.
    Integer {
        /// Socket value.
        value: i64,
    },
    /// Finite floating-point value for a float socket.
    Float {
        /// Socket value.
        value: f64,
    },
    /// Three finite components for a vector socket.
    Vector {
        /// X, Y and Z components.
        value: [f64; 3],
    },
    /// Four finite components for a color socket.
    Color {
        /// Red, green, blue and alpha components.
        value: [f64; 4],
    },
    /// Name of a material in the recipe for a material socket.
    Material {
        /// Recipe material name.
        value: String,
    },
    /// Name of an object in the recipe for an object socket.
    Object {
        /// Recipe object name.
        value: String,
    },
    /// Nonempty deterministic seed stream name for an integer or float socket.
    Seed {
        /// Seed stream name.
        stream: String,
    },
    /// The generation request's seed, unchanged, for an integer socket.
    RequestSeed {},
    /// Name of an entry in [`BlenderOperations::materials`] for a material socket.
    NamedMaterial {
        /// Key in [`BlenderOperations::materials`].
        value: String,
    },
}

/// Source for the final material assigned to a recipe object.
///
/// A shader group must expose exactly one shader output. Shader-group inputs cannot use material
/// or named-material values; other input values follow [`NodeInput`] socket compatibility rules.
/// `named` refers to an entry of [`BlenderOperations::materials`] and is valid only as an object
/// material source, not as such an entry itself.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
#[non_exhaustive]
pub enum MaterialSource {
    /// Use a material datablock from a Blender resource file.
    Library {
        /// Key in [`BlenderOperations::resources`].
        resource: String,
        /// Material datablock name in the resource file.
        material: String,
    },
    /// Create a material from a shader node group in a Blender resource file.
    ShaderGroup {
        /// Key in [`BlenderOperations::resources`].
        resource: String,
        /// Shader node group name in the resource file.
        group: String,
        /// Typed values for shader-group inputs, keyed by identifier or unique display name.
        #[serde(default)]
        inputs: BTreeMap<String, NodeInput>,
    },
    /// Use an entry of [`BlenderOperations::materials`].
    Named {
        /// Key in [`BlenderOperations::materials`].
        material: String,
    },
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum MaterialResourceKey {
    Library { resource: String, material: String },
    ShaderGroup { resource: String, group: String },
}

/// Decode and validate the Blender-specific extension if present.
///
/// # Errors
///
/// Returns an error when the extension cannot be decoded or violates its schema.
pub fn parse_operations(recipe: &AssetRecipe) -> Result<Option<BlenderOperations>> {
    let Some(value) = recipe.extensions.get(OPERATIONS_EXTENSION) else {
        return Ok(None);
    };
    let operations: BlenderOperations = serde_json::from_value(value.clone()).map_err(|e| {
        Error::InvalidRecipe(format!("invalid {OPERATIONS_EXTENSION} extension: {e}"))
    })?;
    validate_operations(recipe, &operations)?;
    Ok(Some(operations))
}

/// Validate the extension and resource file identities before Blender scene mutation.
///
/// # Errors
///
/// Returns an error when the extension is invalid or a resource is missing, oversized, or has a
/// digest that differs from its declared identity.
pub fn validate(recipe: &AssetRecipe) -> Result<()> {
    if let Some(operations) = parse_operations(recipe)? {
        for resource in operations.resources.values() {
            verify_resource_digest(resource)?;
        }
    }
    Ok(())
}

/// Check that the request seed fits every `request_seed` input before Blender scene mutation.
///
/// # Errors
///
/// Returns an error when the extension is invalid or a `request_seed` input receives a seed
/// above `2^31-1`, Blender's integer socket maximum.
pub(crate) fn validate_request_seed(recipe: &AssetRecipe, seed: Seed) -> Result<()> {
    match parse_operations(recipe)? {
        Some(operations) => check_request_seed(&operations, seed),
        None => Ok(()),
    }
}

fn check_request_seed(operations: &BlenderOperations, seed: Seed) -> Result<()> {
    if i32::try_from(seed.0).is_err() && uses_request_seed(operations) {
        return Err(invalid(format!(
            "request seed {} exceeds the Blender integer socket maximum {}",
            seed.0,
            i32::MAX
        )));
    }
    Ok(())
}

/// Returns every `.blend` and declared sidecar dependency, in stable order.
///
/// # Errors
///
/// Returns an error when the Blender operations extension is invalid.
pub fn input_files(recipe: &AssetRecipe) -> Result<Vec<PathBuf>> {
    let Some(operations) = parse_operations(recipe)? else {
        return Ok(Vec::new());
    };
    let mut paths = BTreeSet::new();
    for resource in operations.resources.values() {
        paths.insert(resource.path.clone());
        paths.extend(resource.dependencies.iter().cloned());
    }
    Ok(paths.into_iter().collect())
}

/// Append resource datablocks and apply ordered modifiers/material sources to recipe objects.
/// Core recipe objects and their regular materials must already exist in the current document.
///
/// # Errors
///
/// Returns an error when the extension or resource identity is invalid, a requested datablock or
/// object cannot be resolved, or Blender rejects preflight or application.
pub fn apply(
    session: &BlenderSession,
    project: &BlendProject,
    recipe: &AssetRecipe,
    seed: Seed,
) -> Result<()> {
    let Some(operations) = parse_operations(recipe)? else {
        return Ok(());
    };
    for resource in operations.resources.values() {
        verify_resource_digest(resource)?;
    }
    check_request_seed(&operations, seed)?;
    // Append each distinct requested datablock once and retain the returned Blender identity.
    let groups = append_geometry_groups(session, project, &operations)?;
    let materials = append_operation_materials(session, project, &operations)?;
    session
        .with_python(|access| {
            apply_with_python(access, recipe, &operations, &groups, &materials, seed)
        })
        .map_err(backend)
}

/// Append each unique geometry node group referenced by `operations` once.
fn append_geometry_groups(
    session: &BlenderSession,
    project: &BlendProject,
    operations: &BlenderOperations,
) -> Result<GroupHandles> {
    let mut groups = BTreeMap::new();
    for object_ops in operations.objects.values() {
        for modifier in &object_ops.modifiers {
            if let ModifierSpec::GeometryNodes {
                resource, group, ..
            } = modifier
            {
                append_geometry_group(session, project, operations, resource, group, &mut groups)?;
            }
        }
    }
    Ok(groups)
}

/// Append one geometry node group into `groups` if it has not been loaded yet.
fn append_geometry_group(
    session: &BlenderSession,
    project: &BlendProject,
    operations: &BlenderOperations,
    resource: &str,
    group: &str,
    groups: &mut GroupHandles,
) -> Result<()> {
    let key = (resource.to_owned(), group.to_owned());
    let Entry::Vacant(entry) = groups.entry(key) else {
        return Ok(());
    };
    let path = &operations.resources[resource].path;
    blender_generator::disable_scripts_auto_execute(session)?;
    let handle = append_node_group_handle(session, project, path, group, "node group")?;
    entry.insert(handle);
    Ok(())
}

/// Append each unique material and shader node group referenced by `operations` once.
fn append_operation_materials(
    session: &BlenderSession,
    project: &BlendProject,
    operations: &BlenderOperations,
) -> Result<MaterialHandles> {
    let mut materials = BTreeMap::new();
    let material_sources = operations
        .objects
        .values()
        .filter_map(|object_ops| object_ops.material.as_ref())
        .chain(operations.materials.values());
    for source in material_sources {
        append_material_source(session, project, operations, source, &mut materials)?;
    }
    Ok(materials)
}

/// Append one node group datablock from `path` and clone its Python handle.
fn append_node_group_handle(
    session: &BlenderSession,
    project: &BlendProject,
    path: &Path,
    group: &str,
    kind_label: &str,
) -> Result<PyHandle> {
    let mut loaded = project
        .append_node_groups(path, &[group])
        .map_err(backend)?;
    let tree = loaded
        .pop()
        .ok_or_else(|| Error::Backend(format!("BLR appended no {kind_label} {group:?}")))?;
    session
        .with_python(|access| Ok(tree.__pyo3_obj().clone_ref(access.raw_python())))
        .map_err(backend)
}

/// Append one library material datablock from `path` and clone its Python handle.
fn append_library_material_handle(
    session: &BlenderSession,
    project: &BlendProject,
    path: &Path,
    material: &str,
) -> Result<PyHandle> {
    let mut loaded = project
        .append_materials(path, &[material])
        .map_err(backend)?;
    let mat = loaded
        .pop()
        .ok_or_else(|| Error::Backend(format!("BLR appended no material {material:?}")))?;
    session
        .with_python(|access| Ok(mat.__pyo3_obj().clone_ref(access.raw_python())))
        .map_err(backend)
}

/// Derive the deduplication key and resource name for an external material source.
fn external_material_key(source: &MaterialSource) -> Option<(MaterialResourceKey, &str)> {
    match source {
        MaterialSource::Library { resource, material } => Some((
            MaterialResourceKey::Library {
                resource: resource.clone(),
                material: material.clone(),
            },
            resource.as_str(),
        )),
        MaterialSource::ShaderGroup {
            resource, group, ..
        } => Some((
            MaterialResourceKey::ShaderGroup {
                resource: resource.clone(),
                group: group.clone(),
            },
            resource.as_str(),
        )),
        MaterialSource::Named { .. } => None,
    }
}

fn append_material_source(
    session: &BlenderSession,
    project: &BlendProject,
    operations: &BlenderOperations,
    source: &MaterialSource,
    materials: &mut MaterialHandles,
) -> Result<()> {
    let Some((key, resource)) = external_material_key(source) else {
        return Ok(());
    };
    let Entry::Vacant(entry) = materials.entry(key) else {
        return Ok(());
    };
    let path = &operations.resources[resource].path;
    blender_generator::disable_scripts_auto_execute(session)?;
    let handle = match entry.key() {
        MaterialResourceKey::Library { material, .. } => {
            append_library_material_handle(session, project, path, material)?
        }
        MaterialResourceKey::ShaderGroup { group, .. } => {
            append_node_group_handle(session, project, path, group, "shader group")?
        }
    };
    entry.insert(handle);
    Ok(())
}

/// Preflight all targets, interfaces, and materials, then mutate the Blender scene in order.
fn apply_with_python(
    access: SessionAccess<'_, '_>,
    recipe: &AssetRecipe,
    operations: &BlenderOperations,
    groups: &GroupHandles,
    materials: &MaterialHandles,
    seed: Seed,
) -> result::Result<(), BlError> {
    let py = access.raw_python();
    let bpy = py.import("bpy")?;
    // Resolve every target, interface, socket type, and shader output before changing
    // modifier stacks or material slots.
    preflight_operations(py, &bpy, operations, groups, materials)?;
    // Retain core material datablock identities before extension sources replace slots.
    let core_materials = capture_core_materials(&bpy, recipe)?;
    let mut context = ResourceApplyContext {
        groups,
        materials,
        core_materials: &core_materials,
        named_materials: BTreeMap::new(),
        seed,
    };
    build_named_materials(py, operations, &mut context)?;
    apply_object_operations(access, py, &bpy, operations, &context)
}

/// Validate all object targets, modifier interfaces, and material sources before scene mutation.
fn preflight_operations(
    py: Python<'_>,
    bpy: &Bound<'_, PyAny>,
    operations: &BlenderOperations,
    groups: &GroupHandles,
    materials: &MaterialHandles,
) -> PyResult<()> {
    let objects = bpy.getattr("data")?.getattr("objects")?;
    for (object_name, object_ops) in &operations.objects {
        preflight_object_operations(py, &objects, object_name, object_ops, groups, materials)?;
    }
    for source in operations.materials.values() {
        preflight_material_source(py, source, materials)?;
    }
    Ok(())
}

/// Validate one object target, its modifier inputs, and its material source.
fn preflight_object_operations(
    py: Python<'_>,
    objects: &Bound<'_, PyAny>,
    object_name: &str,
    object_ops: &ObjectOperations,
    groups: &GroupHandles,
    materials: &MaterialHandles,
) -> PyResult<()> {
    let _object = objects.get_item(object_name)?;
    for modifier in &object_ops.modifiers {
        preflight_modifier(py, modifier, groups)?;
    }
    if let Some(source) = &object_ops.material {
        preflight_material_source(py, source, materials)?;
    }
    Ok(())
}

/// Validate one geometry-nodes modifier's appended tree type, interface, and input values.
fn preflight_modifier(
    py: Python<'_>,
    modifier: &ModifierSpec,
    groups: &GroupHandles,
) -> PyResult<()> {
    let ModifierSpec::GeometryNodes {
        resource,
        group,
        inputs,
    } = modifier
    else {
        return Ok(());
    };
    let tree = groups
        .get(&(resource.clone(), group.clone()))
        .ok_or_else(|| PyValueError::new_err("appended geometry group identity missing"))?
        .bind(py);
    if py_str_attr(tree, "bl_idname")? != "GeometryNodeTree" {
        return Err(PyTypeError::new_err(format!(
            "node group {group:?} is not a GeometryNodeTree"
        )));
    }
    let interface = tree.getattr("interface")?;
    validate_geometry_interface(&interface)?;
    preflight_inputs(&interface, inputs, true)
}

/// Build all named materials into `context` before any modifier input or object uses them.
fn build_named_materials(
    py: Python<'_>,
    operations: &BlenderOperations,
    context: &mut ResourceApplyContext<'_>,
) -> PyResult<()> {
    // Shader-group inputs cannot reference named materials, so each named material is
    // built before any node input or object source can use it.
    let mut named_materials = BTreeMap::new();
    for (name, source) in &operations.materials {
        let material = build_material(py, name, source, context)?;
        named_materials.insert(name.clone(), material.unbind());
    }
    context.named_materials = named_materials;
    Ok(())
}

/// Apply ordered modifiers and optional material overrides to each configured recipe object.
fn apply_object_operations(
    access: SessionAccess<'_, '_>,
    py: Python<'_>,
    bpy: &Bound<'_, PyAny>,
    operations: &BlenderOperations,
    context: &ResourceApplyContext<'_>,
) -> result::Result<(), BlError> {
    let objects = bpy.getattr("data")?.getattr("objects")?;
    for (object_name, object_ops) in &operations.objects {
        let object = objects.get_item(object_name)?;
        for spec in &object_ops.modifiers {
            apply_modifier(access, py, object_name, spec, context)?;
        }
        if let Some(source) = &object_ops.material {
            apply_material(access, py, object_name, &object, source, context)?;
        }
    }
    Ok(())
}

fn preflight_material_source(
    py: Python<'_>,
    source: &MaterialSource,
    materials: &MaterialHandles,
) -> PyResult<()> {
    let MaterialSource::ShaderGroup {
        resource,
        group,
        inputs,
    } = source
    else {
        return Ok(());
    };
    let tree = materials
        .get(&MaterialResourceKey::ShaderGroup {
            resource: resource.clone(),
            group: group.clone(),
        })
        .ok_or_else(|| PyValueError::new_err("appended shader group identity missing"))?
        .bind(py);
    if py_str_attr(tree, "bl_idname")? != "ShaderNodeTree" {
        return Err(PyTypeError::new_err(format!(
            "node group {group:?} is not a ShaderNodeTree"
        )));
    }
    resolve_surface_output(tree)?;
    preflight_inputs(&tree.getattr("interface")?, inputs, false)
}

fn preflight_inputs(
    interface: &Bound<'_, PyAny>,
    inputs: &BTreeMap<String, NodeInput>,
    allow_material_inputs: bool,
) -> PyResult<()> {
    for (key, value) in inputs {
        preflight_single_input(interface, key, value, allow_material_inputs)?;
    }
    Ok(())
}

/// Verify one node input's material eligibility, socket existence, and type compatibility.
fn preflight_single_input(
    interface: &Bound<'_, PyAny>,
    key: &str,
    value: &NodeInput,
    allow_material_inputs: bool,
) -> PyResult<()> {
    let is_material = matches!(
        value,
        NodeInput::Material { .. } | NodeInput::NamedMaterial { .. }
    );
    if is_material && !allow_material_inputs {
        return Err(PyTypeError::new_err(
            "material inputs are supported only on geometry node groups",
        ));
    }
    let socket = resolve_interface_socket(interface, key)?;
    let socket_type = py_str_attr(&socket, "bl_socket_idname")?;
    if !input_compatible(value, &socket_type) {
        return Err(PyTypeError::new_err(format!(
            "input {key:?} value type is incompatible with {socket_type}"
        )));
    }
    Ok(())
}

fn capture_core_materials(
    bpy: &Bound<'_, PyAny>,
    recipe: &AssetRecipe,
) -> PyResult<BTreeMap<String, Py<PyAny>>> {
    let objects = bpy.getattr("data")?.getattr("objects")?;
    let mut captured = BTreeMap::new();
    for (material_id, definition) in &recipe.materials {
        let identity = capture_core_material(bpy, &objects, recipe, material_id, *definition)?;
        captured.insert(material_id.clone(), identity);
    }
    Ok(captured)
}

/// Capture an existing scene material for `material_id` or build one from its core definition.
fn capture_core_material(
    bpy: &Bound<'_, PyAny>,
    objects: &Bound<'_, PyAny>,
    recipe: &AssetRecipe,
    material_id: &str,
    definition: simforge_core::Material,
) -> PyResult<Py<PyAny>> {
    if let Some(identity) = find_existing_core_material(objects, recipe, material_id)? {
        return Ok(identity);
    }
    // Build it as recipe objects' materials are built, including Principled Alpha.
    Ok(blender_generator::make_material(
        bpy.py(),
        bpy,
        &format!("SimForgeInputMaterial_{material_id}"),
        definition,
    )?
    .unbind())
}

/// Look up the first non-none active material among recipe objects referencing `material_id`.
fn find_existing_core_material(
    objects: &Bound<'_, PyAny>,
    recipe: &AssetRecipe,
    material_id: &str,
) -> PyResult<Option<Py<PyAny>>> {
    for object_spec in &recipe.objects {
        if object_spec.material.as_deref() == Some(material_id) {
            let material = objects
                .get_item(object_spec.name.as_str())?
                .getattr("active_material")?;
            if !material.is_none() {
                return Ok(Some(material.unbind()));
            }
        }
    }
    Ok(None)
}

fn validate_geometry_interface(interface: &Bound<'_, PyAny>) -> PyResult<()> {
    let mut input_types = Vec::new();
    let mut first_output = None;
    for item in interface.getattr("items_tree")?.try_iter()? {
        collect_geometry_socket(&item?, &mut input_types, &mut first_output)?;
    }
    if first_output.as_deref() != Some("NodeSocketGeometry") {
        return Err(PyValueError::new_err(
            "geometry node group must expose Geometry as its first output socket",
        ));
    }
    // A generator group has no Geometry input; a modifier group takes it first.
    if let Some(position) = input_types.iter().position(|t| t == "NodeSocketGeometry")
        && position != 0
    {
        return Err(PyValueError::new_err(
            "geometry node group must expose its Geometry input as the first input socket",
        ));
    }
    Ok(())
}

/// Record the socket type of one geometry interface item into `input_types` or `first_output`.
fn collect_geometry_socket(
    item: &Bound<'_, PyAny>,
    input_types: &mut Vec<String>,
    first_output: &mut Option<String>,
) -> PyResult<()> {
    if py_str_attr(item, "item_type")? != "SOCKET" {
        return Ok(());
    }
    let socket_type = py_str_attr(item, "bl_socket_idname")?;
    if py_str_attr(item, "in_out")? == "INPUT" {
        input_types.push(socket_type);
    } else if first_output.is_none() {
        *first_output = Some(socket_type);
    }
    Ok(())
}

fn validate_operations(recipe: &AssetRecipe, operations: &BlenderOperations) -> Result<()> {
    if operations.schema_version != OPERATIONS_SCHEMA_VERSION {
        return Err(invalid(format!(
            "unsupported Blender operations schema version {} (expected {OPERATIONS_SCHEMA_VERSION})",
            operations.schema_version
        )));
    }
    let object_names: BTreeSet<_> = recipe.objects.iter().map(|o| o.name.as_str()).collect();
    for name in operations.objects.keys() {
        if !object_names.contains(name.as_str()) {
            return Err(invalid(format!(
                "operations reference unknown object {name:?}"
            )));
        }
    }
    for (name, resource) in &operations.resources {
        validate_resource_entry(name, resource)?;
    }
    validate_object_operations(recipe, operations, &object_names)?;
    validate_named_materials(recipe, operations, &object_names)
}

/// Validate one resource key, file path, BLAKE3 hex string, and dependency paths.
fn validate_resource_entry(name: &str, resource: &BlendResource) -> Result<()> {
    if name.trim().is_empty() {
        return Err(invalid("resource key must not be empty"));
    }
    if resource.path.as_os_str().is_empty() {
        return Err(invalid(format!("resource {name:?} has an empty path")));
    }
    if resource.blake3.len() != 64 || !resource.blake3.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(invalid(format!(
            "resource {name:?} blake3 must be 64 hexadecimal digits"
        )));
    }
    if resource
        .dependencies
        .iter()
        .any(|p| p.as_os_str().is_empty())
    {
        return Err(invalid(format!(
            "resource {name:?} has an empty dependency path"
        )));
    }
    Ok(())
}

/// Validate every object's ordered modifiers and optional material source.
fn validate_object_operations(
    recipe: &AssetRecipe,
    operations: &BlenderOperations,
    object_names: &BTreeSet<&str>,
) -> Result<()> {
    for ops in operations.objects.values() {
        for modifier in &ops.modifiers {
            validate_modifier_spec(modifier, recipe, operations, object_names)?;
        }
        if let Some(source) = &ops.material {
            validate_material_source(source, recipe, operations, object_names)?;
        }
    }
    Ok(())
}

/// Validate one modifier entry's resource references, parameter bounds, and node inputs.
fn validate_modifier_spec(
    modifier: &ModifierSpec,
    recipe: &AssetRecipe,
    operations: &BlenderOperations,
    object_names: &BTreeSet<&str>,
) -> Result<()> {
    match modifier {
        ModifierSpec::GeometryNodes {
            resource,
            group,
            inputs,
        } => {
            require_resource(operations, resource)?;
            nonempty(group, "node group")?;
            validate_inputs(inputs, recipe, operations, object_names)
        }
        ModifierSpec::Triangulate => Ok(()),
        ModifierSpec::DecimateCollapse { ratio } => validate_finite_range(
            *ratio,
            0.0..=1.0,
            "DecimateCollapse ratio must be finite and in [0, 1]",
        ),
        ModifierSpec::DecimateUnsubdivide { iterations } => {
            if *iterations == 0 {
                Err(invalid("DecimateUnsubdivide iterations must be positive"))
            } else {
                Ok(())
            }
        }
        ModifierSpec::DecimatePlanar { angle_limit } => validate_finite_range(
            *angle_limit,
            0.0..=consts::PI,
            "DecimatePlanar angle_limit must be finite and in [0, pi]",
        ),
    }
}

/// Check that `value` is finite and lies inside `range`, returning `message` otherwise.
fn validate_finite_range(value: f64, range: RangeInclusive<f64>, message: &str) -> Result<()> {
    if !value.is_finite() || !range.contains(&value) {
        return Err(invalid(message));
    }
    Ok(())
}

fn uses_request_seed(operations: &BlenderOperations) -> bool {
    let shader_inputs = |source: &MaterialSource| match source {
        MaterialSource::ShaderGroup { inputs, .. } => inputs
            .values()
            .any(|input| matches!(input, NodeInput::RequestSeed {})),
        _ => false,
    };
    operations.materials.values().any(shader_inputs)
        || operations.objects.values().any(|ops| {
            ops.material.as_ref().is_some_and(shader_inputs)
                || ops.modifiers.iter().any(|modifier| match modifier {
                    ModifierSpec::GeometryNodes { inputs, .. } => inputs
                        .values()
                        .any(|input| matches!(input, NodeInput::RequestSeed {})),
                    _ => false,
                })
        })
}

fn validate_named_materials(
    recipe: &AssetRecipe,
    operations: &BlenderOperations,
    object_names: &BTreeSet<&str>,
) -> Result<()> {
    let referenced = collect_referenced_named_materials(operations);
    for (name, source) in &operations.materials {
        nonempty(name, "named material key")?;
        if matches!(source, MaterialSource::Named { .. }) {
            return Err(invalid(format!(
                "named material {name:?} must be a library or shader_group source"
            )));
        }
        validate_material_source(source, recipe, operations, object_names)?;
        if !referenced.contains(name.as_str()) {
            return Err(invalid(format!(
                "named material {name:?} is not referenced by any node input or object"
            )));
        }
    }
    Ok(())
}

/// Collect every named material key referenced by object materials or geometry node inputs.
fn collect_referenced_named_materials(operations: &BlenderOperations) -> BTreeSet<&str> {
    let mut referenced = BTreeSet::new();
    for ops in operations.objects.values() {
        if let Some(MaterialSource::Named { material }) = &ops.material {
            referenced.insert(material.as_str());
        }
        for modifier in &ops.modifiers {
            if let ModifierSpec::GeometryNodes { inputs, .. } = modifier {
                referenced.extend(inputs.values().filter_map(|input| match input {
                    NodeInput::NamedMaterial { value } => Some(value.as_str()),
                    _ => None,
                }));
            }
        }
    }
    referenced
}

fn validate_material_source(
    source: &MaterialSource,
    recipe: &AssetRecipe,
    operations: &BlenderOperations,
    objects: &BTreeSet<&str>,
) -> Result<()> {
    match source {
        MaterialSource::Library { resource, material } => {
            require_resource(operations, resource)?;
            nonempty(material, "material")
        }
        MaterialSource::ShaderGroup {
            resource,
            group,
            inputs,
        } => {
            require_resource(operations, resource)?;
            nonempty(group, "shader group")?;
            validate_inputs(inputs, recipe, operations, objects)
        }
        MaterialSource::Named { material } if operations.materials.contains_key(material) => Ok(()),
        MaterialSource::Named { material } => Err(invalid(format!(
            "object material references missing named material {material:?}"
        ))),
    }
}

fn validate_inputs(
    inputs: &BTreeMap<String, NodeInput>,
    recipe: &AssetRecipe,
    operations: &BlenderOperations,
    objects: &BTreeSet<&str>,
) -> Result<()> {
    for (key, input) in inputs {
        nonempty(key, "node input key")?;
        validate_numeric_input(input)?;
        validate_reference_input(input, recipe, operations, objects)?;
    }
    Ok(())
}

/// Validate range and finiteness for numeric `NodeInput` variants.
fn validate_numeric_input(input: &NodeInput) -> Result<()> {
    match input {
        NodeInput::Integer { value } if i32::try_from(*value).is_err() => Err(invalid(format!(
            "node integer input {value} exceeds Blender's signed 32-bit integer socket range"
        ))),
        NodeInput::Float { value } if !value.is_finite() => {
            Err(invalid("node float input must be finite"))
        }
        NodeInput::Vector { value } if value.iter().any(|v| !v.is_finite()) => {
            Err(invalid("node vector input must be finite"))
        }
        NodeInput::Color { value } if value.iter().any(|v| !v.is_finite()) => {
            Err(invalid("node color input must be finite"))
        }
        _ => Ok(()),
    }
}

/// Validate target existence and stream names for reference `NodeInput` variants.
fn validate_reference_input(
    input: &NodeInput,
    recipe: &AssetRecipe,
    operations: &BlenderOperations,
    objects: &BTreeSet<&str>,
) -> Result<()> {
    match input {
        NodeInput::Material { value } => {
            if !recipe.materials.contains_key(value) {
                return Err(invalid(format!(
                    "node input references missing recipe material {value:?}"
                )));
            }
        }
        NodeInput::Object { value } => {
            if !objects.contains(value.as_str()) {
                return Err(invalid(format!(
                    "node input references missing recipe object {value:?}"
                )));
            }
        }
        NodeInput::NamedMaterial { value } => {
            if !operations.materials.contains_key(value) {
                return Err(invalid(format!(
                    "node input references missing named material {value:?}"
                )));
            }
        }
        NodeInput::Seed { stream } => nonempty(stream, "seed stream")?,
        _ => {}
    }
    Ok(())
}

fn require_resource(operations: &BlenderOperations, name: &str) -> Result<()> {
    if operations.resources.contains_key(name) {
        Ok(())
    } else {
        Err(invalid(format!(
            "operation references missing Blender resource {name:?}"
        )))
    }
}

fn verify_resource_digest(resource: &BlendResource) -> Result<()> {
    let path = resolve(&resource.path);
    let metadata = fs::metadata(&path)?;
    if !metadata.is_file() {
        return Err(invalid(format!(
            "Blender resource is not a regular file: {}",
            path.display()
        )));
    }
    if metadata.len() > MAX_RESOURCE_BYTES {
        return Err(invalid(format!(
            "Blender resource exceeds {MAX_RESOURCE_BYTES} byte limit"
        )));
    }
    let hash = hash_bounded_file(File::open(&path)?)?;
    if hash.to_hex().as_str() != resource.blake3.to_ascii_lowercase() {
        return Err(invalid(format!(
            "Blender resource digest mismatch: {}",
            path.display()
        )));
    }
    Ok(())
}

/// Stream-hash `file` with BLAKE3 while enforcing `MAX_RESOURCE_BYTES`.
fn hash_bounded_file(mut file: File) -> Result<blake3::Hash> {
    let mut hasher = blake3::Hasher::new();
    let mut buf = vec![0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let count = file.read(&mut buf)?;
        if count == 0 {
            break;
        }
        total = total
            .checked_add(count as u64)
            .ok_or_else(|| invalid("resource size overflow"))?;
        if total > MAX_RESOURCE_BYTES {
            return Err(invalid(
                "Blender resource grew beyond byte limit while hashing",
            ));
        }
        hasher.update(&buf[..count]);
    }
    Ok(hasher.finalize())
}

fn resolve(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_owned()
    } else {
        env::current_dir().unwrap_or_default().join(path)
    }
}
fn invalid(message: impl Into<String>) -> Error {
    Error::InvalidRecipe(message.into())
}
fn backend(error: impl fmt::Display) -> Error {
    Error::Backend(error.to_string())
}
fn nonempty(value: &str, label: &str) -> Result<()> {
    if value.trim().is_empty() {
        Err(invalid(format!("{label} must not be empty")))
    } else {
        Ok(())
    }
}

type PyHandle = Py<PyAny>;
type GroupHandles = BTreeMap<(String, String), PyHandle>;
type MaterialHandles = BTreeMap<MaterialResourceKey, PyHandle>;
type CoreMaterialHandles = BTreeMap<String, PyHandle>;

struct ResourceApplyContext<'a> {
    groups: &'a GroupHandles,
    materials: &'a MaterialHandles,
    core_materials: &'a CoreMaterialHandles,
    named_materials: BTreeMap<String, PyHandle>,
    seed: Seed,
}

/// Read a named string attribute from a Python object.
fn py_str_attr(object: &Bound<'_, PyAny>, attr: &str) -> PyResult<String> {
    object.getattr(attr)?.extract()
}

/// Decimate modifier configuration extracted from `ModifierSpec`.
#[derive(Clone, Copy)]
enum DecimateSpec {
    Collapse(f64),
    Unsubdivide(u32),
    Planar(f64),
}

impl DecimateSpec {
    /// Return the Blender decimate mode enum matching this specification.
    const fn decimate_type(&self) -> &'static DecimateModifier_decimate_type {
        match self {
            Self::Collapse(_) => &DecimateModifier_decimate_type::Collapse,
            Self::Unsubdivide(_) => &DecimateModifier_decimate_type::Unsubdiv,
            Self::Planar(_) => &DecimateModifier_decimate_type::Dissolve,
        }
    }

    /// Apply the decimate type and parameter onto an existing decimate modifier.
    fn configure(self, py: Python<'_>, modifier: &DecimateModifier) -> PyResult<()> {
        modifier.set_decimate_type(py, self.decimate_type())?;
        match self {
            Self::Collapse(ratio) => modifier.set_ratio(py, ratio),
            Self::Unsubdivide(iterations) => modifier.set_iterations(py, i64::from(iterations)),
            Self::Planar(angle_limit) => modifier.set_angle_limit(py, angle_limit),
        }
    }
}

/// Borrowed parameters for attaching and configuring a geometry-nodes modifier.
struct GeometryNodesSpec<'a> {
    resource: &'a str,
    group: &'a str,
    inputs: &'a BTreeMap<String, NodeInput>,
}

fn apply_modifier(
    access: SessionAccess<'_, '_>,
    py: Python<'_>,
    object_name: &str,
    spec: &ModifierSpec,
    context: &ResourceApplyContext<'_>,
) -> result::Result<(), BlError> {
    let object_handle = Object::from_name(access, object_name)
        .map_err(|error| BlError::ValueError(format!("resolve modifier target: {error}")))?;
    match spec {
        ModifierSpec::Triangulate => object_handle
            .add_modifier(access, Modifier_type::Triangulate)
            .map(|_| ()),
        ModifierSpec::DecimateCollapse { ratio } => {
            apply_decimate_modifier(access, py, &object_handle, DecimateSpec::Collapse(*ratio))
        }
        ModifierSpec::DecimateUnsubdivide { iterations } => apply_decimate_modifier(
            access,
            py,
            &object_handle,
            DecimateSpec::Unsubdivide(*iterations),
        ),
        ModifierSpec::DecimatePlanar { angle_limit } => apply_decimate_modifier(
            access,
            py,
            &object_handle,
            DecimateSpec::Planar(*angle_limit),
        ),
        ModifierSpec::GeometryNodes {
            resource,
            group,
            inputs,
        } => {
            let gn_spec = GeometryNodesSpec {
                resource,
                group,
                inputs,
            };
            apply_geometry_nodes_modifier(
                access,
                py,
                object_name,
                &object_handle,
                &gn_spec,
                context,
            )
        }
    }
}

/// Add a decimate modifier to `object_handle` and configure its mode and parameter.
fn apply_decimate_modifier(
    access: SessionAccess<'_, '_>,
    py: Python<'_>,
    object_handle: &Object,
    spec: DecimateSpec,
) -> result::Result<(), BlError> {
    let modifier = object_handle
        .add_modifier(access, Modifier_type::Decimate)?
        .as_decimate(access)?;
    spec.configure(py, &modifier)?;
    Ok(())
}

/// Attach a geometry-nodes modifier, set its inputs, and append a realize-instances pass.
fn apply_geometry_nodes_modifier(
    access: SessionAccess<'_, '_>,
    py: Python<'_>,
    object_name: &str,
    object_handle: &Object,
    spec: &GeometryNodesSpec<'_>,
    context: &ResourceApplyContext<'_>,
) -> result::Result<(), BlError> {
    let tree = context
        .groups
        .get(&(spec.resource.to_owned(), spec.group.to_owned()))
        .ok_or_else(|| PyValueError::new_err("appended geometry group identity missing"))?;
    let node_tree: NodeTree = tree.bind(py).extract()?;
    let geometry_tree = node_tree.downcast::<GeometryNodeTree>(py)?;
    let modifier = object_handle
        .add_geometry_nodes(access, &geometry_tree)
        .map_err(|error| BlError::ValueError(format!("attach geometry nodes: {error}")))?;
    let interface = tree.bind(py).getattr("interface")?;
    for (key, value) in spec.inputs {
        apply_geometry_node_input(access, py, &modifier, &interface, key, value, context)?;
    }
    append_realize_instances_modifier(access, object_name)
}

/// Resolve and assign one input value onto a geometry-nodes modifier.
fn apply_geometry_node_input(
    access: SessionAccess<'_, '_>,
    py: Python<'_>,
    modifier: &NodesModifier,
    interface: &Bound<'_, PyAny>,
    key: &str,
    value: &NodeInput,
    context: &ResourceApplyContext<'_>,
) -> result::Result<(), BlError> {
    let item = resolve_interface_socket(interface, key)?;
    let identifier = py_str_attr(&item, "identifier")?;
    let socket_type = py_str_attr(&item, "bl_socket_idname")?;
    let value = input_value(py, value, &socket_type, context)?;
    if identifier_collides_with_display_name(interface, &identifier)? {
        set_raw_modifier_input(py, modifier, &identifier, value)?;
    } else {
        modifier
            .set_input(access, &identifier, value)
            .map_err(|error| {
                BlError::ValueError(format!("set geometry node input {identifier:?}: {error}"))
            })?;
    }
    Ok(())
}

/// Set a geometry-nodes modifier input directly by RNA identifier when a display name collides.
fn set_raw_modifier_input(
    py: Python<'_>,
    modifier: &NodesModifier,
    identifier: &str,
    value: Bound<'_, PyAny>,
) -> PyResult<()> {
    // BLR's name-first convenience setter cannot express this rare collision;
    // write the exact stable identifier property directly.
    modifier
        .__pyo3_obj()
        .bind(py)
        .getattr("properties")?
        .getattr("inputs")?
        .getattr(identifier)?
        .setattr("value", value)
}

/// Realize the instances a Geometry Nodes modifier outputs, as the legacy Python implementation did
/// at every group output. Later modifiers, baking and every exporter then see the same plain mesh;
/// mesh snapshots and object conversion would otherwise drop instanced geometry.
fn append_realize_instances_modifier(
    access: SessionAccess<'_, '_>,
    object_name: &str,
) -> result::Result<(), BlError> {
    let object = Object::from_name(access, object_name)?;
    let (tree, _realize) = single_node_geometry_tree(
        access,
        &format!("SimForgeRealize_{object_name}"),
        "GeometryNodeRealizeInstances",
    )?;
    object.add_geometry_nodes(access, &tree)?;
    Ok(())
}

/// Create a Geometry Nodes group named `tree_name` that passes its Geometry input through one
/// `node_type` node to its Geometry output, and return the group and that node.
fn single_node_geometry_tree(
    access: SessionAccess<'_, '_>,
    tree_name: &str,
    node_type: &str,
) -> result::Result<(GeometryNodeTree, Node), BlError> {
    use blr::types::nodes::{NodeTreeExt, NodeTreeInterfaceExt, NodeTreeNewExt};

    let tree = GeometryNodeTree::try_new(access, tree_name)?;
    let interface = tree
        .group_interface(access)?
        .ok_or_else(|| BlError::ValueError("geometry group has no interface".into()))?;
    interface.add_geometry_io(access)?;
    let group_input = tree.add_node::<NodeGroupInput>(access)?;
    let node = tree.add_node_by_name(access, node_type)?;
    let group_output = tree.add_node::<NodeGroupOutput>(access)?;
    tree.link(access, &group_input, "Geometry", &node, "Geometry")?;
    tree.link(access, &node, "Geometry", &group_output, "Geometry")?;
    Ok((tree, node))
}

/// Accumulates identifier and display-name socket matches while scanning an interface.
#[derive(Default)]
struct InputSocketLookup<'py> {
    by_id: Option<Bound<'py, PyAny>>,
    name_hit: Option<Bound<'py, PyAny>>,
    name_ambiguous: bool,
}

impl<'py> InputSocketLookup<'py> {
    /// Inspect one interface item and record identifier or display-name matches for `key`.
    fn visit(&mut self, item: Bound<'py, PyAny>, key: &str) -> PyResult<()> {
        if !is_input_socket(&item)? {
            return Ok(());
        }
        let name = py_str_attr(&item, "name")?;
        let identifier = py_str_attr(&item, "identifier")?;
        if identifier == key {
            self.by_id = Some(item.clone());
        }
        if name == key {
            self.name_ambiguous |= self.name_hit.is_some();
            self.name_hit = Some(item);
        }
        Ok(())
    }

    /// Resolve the accumulated match, preferring exact identifier over unique display name.
    fn finish(self, key: &str) -> PyResult<Bound<'py, PyAny>> {
        // Identifiers are the portable stable key. Only fall back to a unique display alias.
        if let Some(hit) = self.by_id {
            return Ok(hit);
        }
        if self.name_ambiguous {
            return Err(PyValueError::new_err(format!(
                "ambiguous node input display name {key:?}; use identifier"
            )));
        }
        self.name_hit
            .ok_or_else(|| PyValueError::new_err(format!("unknown node input {key:?}")))
    }
}

/// Return true if `item` is an input socket entry in a node tree interface.
fn is_input_socket(item: &Bound<'_, PyAny>) -> PyResult<bool> {
    if py_str_attr(item, "item_type")? != "SOCKET" {
        return Ok(false);
    }
    Ok(py_str_attr(item, "in_out")? == "INPUT")
}

fn resolve_interface_socket<'py>(
    interface: &Bound<'py, PyAny>,
    key: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let mut lookup = InputSocketLookup::default();
    for item in interface.getattr("items_tree")?.try_iter()? {
        lookup.visit(item?, key)?;
    }
    lookup.finish(key)
}

fn identifier_collides_with_display_name(
    interface: &Bound<'_, PyAny>,
    identifier: &str,
) -> PyResult<bool> {
    for item in interface.getattr("items_tree")?.try_iter()? {
        if item_collides_with_identifier(&item?, identifier)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Return true if `item` is another input socket whose display name equals `identifier`.
fn item_collides_with_identifier(item: &Bound<'_, PyAny>, identifier: &str) -> PyResult<bool> {
    if !is_input_socket(item)? {
        return Ok(false);
    }
    if py_str_attr(item, "name")? != identifier {
        return Ok(false);
    }
    Ok(py_str_attr(item, "identifier")? != identifier)
}

fn resolve_instance_socket<'py>(
    sockets: &Bound<'py, PyAny>,
    identifier: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let mut found = None;
    for socket in sockets.try_iter()? {
        let socket = socket?;
        if py_str_attr(&socket, "identifier")? == identifier {
            if found.is_some() {
                return Err(PyValueError::new_err(format!(
                    "node instance has duplicate socket identifier {identifier:?}"
                )));
            }
            found = Some(socket);
        }
    }
    found.ok_or_else(|| {
        PyValueError::new_err(format!(
            "node instance has no socket identifier {identifier:?}"
        ))
    })
}

fn input_value<'py>(
    py: Python<'py>,
    input: &NodeInput,
    socket_type: &str,
    context: &ResourceApplyContext<'_>,
) -> PyResult<Bound<'py, PyAny>> {
    use NodeInput as I;
    if !input_compatible(input, socket_type) {
        return Err(PyTypeError::new_err(format!(
            "input value type is incompatible with {socket_type}"
        )));
    }
    match input {
        I::Boolean { value } => Ok(PyBool::new(py, *value).to_owned().into_any()),
        I::Integer { value } => Ok((*value).into_pyobject(py)?.into_any()),
        I::Float { value } => Ok((*value).into_pyobject(py)?.into_any()),
        I::Vector { value } => Ok((*value).into_pyobject(py)?.into_any()),
        I::Color { value } => Ok((*value).into_pyobject(py)?.into_any()),
        I::Material { value } => lookup_material_handle(
            py,
            context.core_materials,
            value,
            &format!("core recipe material identity {value:?} was not captured"),
        ),
        I::Object { value } => object_input_value(py, value),
        I::Seed { stream } => seed_input_value(py, stream, socket_type, context.seed),
        I::RequestSeed {} => request_seed_input_value(py, context.seed),
        I::NamedMaterial { value } => lookup_material_handle(
            py,
            &context.named_materials,
            value,
            &format!("named material {value:?} was not built"),
        ),
    }
}

/// Bind a retained Blender material handle from `materials` or raise a `PyValueError`.
fn lookup_material_handle<'py>(
    py: Python<'py>,
    materials: &BTreeMap<String, PyHandle>,
    key: &str,
    missing_message: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let material = materials
        .get(key)
        .ok_or_else(|| PyValueError::new_err(missing_message.to_owned()))?;
    Ok(material.bind(py).clone())
}

/// Look up a Blender object handle by name from `bpy.data.objects`.
fn object_input_value<'py>(py: Python<'py>, name: &str) -> PyResult<Bound<'py, PyAny>> {
    py.import("bpy")?
        .getattr("data")?
        .getattr("objects")?
        .get_item(name)
}

/// Derive a deterministic Python integer or float value for a `NodeInput::Seed` socket.
fn seed_input_value<'py>(
    py: Python<'py>,
    stream: &str,
    socket_type: &str,
    seed: Seed,
) -> PyResult<Bound<'py, PyAny>> {
    let derived = seed.derive(stream, 0);
    if socket_type.starts_with("NodeSocketInt") {
        // Blender integer sockets hold a signed 32-bit value; keep the top 31 bits.
        Ok((derived.0 >> 33).into_pyobject(py)?.into_any())
    } else {
        Ok(derived
            .unit_f64("blender:operations", 0)
            .into_pyobject(py)?
            .into_any())
    }
}

/// Convert the request seed into a signed 32-bit Python integer for `NodeInput::RequestSeed`.
fn request_seed_input_value(py: Python<'_>, seed: Seed) -> PyResult<Bound<'_, PyAny>> {
    let value = i32::try_from(seed.0).map_err(|_| {
        PyValueError::new_err(format!(
            "request seed {} exceeds the Blender integer socket maximum {}",
            seed.0,
            i32::MAX
        ))
    })?;
    Ok(value.into_pyobject(py)?.into_any())
}

fn input_compatible(input: &NodeInput, socket_type: &str) -> bool {
    use NodeInput as I;
    match input {
        I::Boolean { .. } => socket_type == "NodeSocketBool",
        I::Integer { .. } | I::RequestSeed {} => socket_type.starts_with("NodeSocketInt"),
        I::Float { .. } => socket_type.starts_with("NodeSocketFloat"),
        I::Seed { .. } => {
            socket_type.starts_with("NodeSocketInt") || socket_type.starts_with("NodeSocketFloat")
        }
        I::Vector { .. } => socket_type.starts_with("NodeSocketVector"),
        I::Color { .. } => socket_type == "NodeSocketColor",
        I::Material { .. } | I::NamedMaterial { .. } => socket_type == "NodeSocketMaterial",
        I::Object { .. } => socket_type == "NodeSocketObject",
    }
}

fn apply_material(
    access: SessionAccess<'_, '_>,
    py: Python<'_>,
    object_name: &str,
    object: &Bound<'_, PyAny>,
    source: &MaterialSource,
    context: &ResourceApplyContext<'_>,
) -> PyResult<()> {
    // An object's shader-group material takes its node group's name; the other sources keep
    // the name of the material they resolve to.
    let name = match source {
        MaterialSource::ShaderGroup { group, .. } => group.as_str(),
        _ => "",
    };
    let material = build_material(py, name, source, context)?;
    // Clear existing slots, then retain and append the exact returned library/material identity.
    let slots = object.getattr("data")?.getattr("materials")?;
    slots.call_method0("clear")?;
    slots.call_method1("append", (&material,))?;
    append_material_override_modifier(access, object_name, &material)?;
    Ok(())
}

/// Resolve a material source to a Blender material. A shader-group source creates a new material
/// named `name` (Blender appends a numeric suffix if that name is taken).
fn build_material<'py>(
    py: Python<'py>,
    name: &str,
    source: &MaterialSource,
    context: &ResourceApplyContext<'_>,
) -> PyResult<Bound<'py, PyAny>> {
    match source {
        MaterialSource::Library { resource, material } => Ok(context
            .materials
            .get(&MaterialResourceKey::Library {
                resource: resource.clone(),
                material: material.clone(),
            })
            .ok_or_else(|| PyValueError::new_err("appended material identity missing"))?
            .bind(py)
            .clone()),
        MaterialSource::Named { material } => lookup_material_handle(
            py,
            &context.named_materials,
            material,
            &format!("named material {material:?} was not built"),
        ),
        MaterialSource::ShaderGroup {
            resource,
            group,
            inputs,
        } => build_shader_group_material(py, name, resource, group, inputs, context),
    }
}

/// Node tree handles for a newly created material stripped down to its Material Output node.
struct EmptyNodeMaterial<'py> {
    material: Bound<'py, PyAny>,
    nodes: Bound<'py, PyAny>,
    links: Bound<'py, PyAny>,
    output: Bound<'py, PyAny>,
}

/// Instantiate a new Blender material driven by an appended shader node group.
fn build_shader_group_material<'py>(
    py: Python<'py>,
    name: &str,
    resource: &str,
    group: &str,
    inputs: &BTreeMap<String, NodeInput>,
    context: &ResourceApplyContext<'_>,
) -> PyResult<Bound<'py, PyAny>> {
    let key = MaterialResourceKey::ShaderGroup {
        resource: resource.to_owned(),
        group: group.to_owned(),
    };
    let shader_tree = context
        .materials
        .get(&key)
        .ok_or_else(|| PyValueError::new_err("appended shader group identity missing"))?
        .bind(py);
    let empty = create_empty_node_material(py, name)?;
    let surface = resolve_surface_output(shader_tree)?;
    let instance = empty.nodes.call_method1("new", ("ShaderNodeGroup",))?;
    instance.setattr("node_tree", shader_tree)?;
    set_shader_group_inputs(py, shader_tree, &instance, inputs, context)?;
    link_shader_group_output(&empty.links, &instance, &surface, &empty.output)?;
    Ok(empty.material)
}

/// Create a new node-enabled material and strip seeded default nodes except `Material Output`.
fn create_empty_node_material<'py>(
    py: Python<'py>,
    name: &str,
) -> PyResult<EmptyNodeMaterial<'py>> {
    let material = py
        .import("bpy")?
        .getattr("data")?
        .getattr("materials")?
        .call_method1("new", (name,))?;
    material.setattr("use_nodes", true)?;
    prepare_shader_node_tree(material)
}

/// Retrieve `nodes`, `links`, and `Material Output` for `material` and drop seeded nodes.
fn prepare_shader_node_tree(material: Bound<'_, PyAny>) -> PyResult<EmptyNodeMaterial<'_>> {
    let tree = material.getattr("node_tree")?;
    let nodes = tree.getattr("nodes")?;
    let links = tree.getattr("links")?;
    let output = nodes.get_item("Material Output")?;
    // New node materials start with a Principled BSDF. Exporters that take the first
    // Principled node, such as Blender's USD preview-surface writer, would read that
    // unused node instead of the shader group, so keep only the output.
    remove_non_output_nodes(&nodes, &output)?;
    Ok(EmptyNodeMaterial {
        material,
        nodes,
        links,
        output,
    })
}

/// Remove every node in `nodes` whose Blender RNA pointer differs from `output`.
fn remove_non_output_nodes(nodes: &Bound<'_, PyAny>, output: &Bound<'_, PyAny>) -> PyResult<()> {
    let output_pointer: usize = output.call_method0("as_pointer")?.extract()?;
    let seeded = nodes.try_iter()?.collect::<PyResult<Vec<_>>>()?;
    for node in seeded {
        if node.call_method0("as_pointer")?.extract::<usize>()? != output_pointer {
            nodes.call_method1("remove", (node,))?;
        }
    }
    Ok(())
}

/// Assign all configured input values onto a `ShaderNodeGroup` node instance.
fn set_shader_group_inputs(
    py: Python<'_>,
    shader_tree: &Bound<'_, PyAny>,
    instance: &Bound<'_, PyAny>,
    inputs: &BTreeMap<String, NodeInput>,
    context: &ResourceApplyContext<'_>,
) -> PyResult<()> {
    let interface = shader_tree.getattr("interface")?;
    for (input_key, value) in inputs {
        set_shader_group_input(py, &interface, instance, input_key, value, context)?;
    }
    Ok(())
}

/// Resolve and set one `ShaderNodeGroup` input socket default value.
fn set_shader_group_input(
    py: Python<'_>,
    interface: &Bound<'_, PyAny>,
    instance: &Bound<'_, PyAny>,
    input_key: &str,
    value: &NodeInput,
    context: &ResourceApplyContext<'_>,
) -> PyResult<()> {
    let item = resolve_interface_socket(interface, input_key)?;
    let socket_id = py_str_attr(&item, "identifier")?;
    let socket_type = py_str_attr(&item, "bl_socket_idname")?;
    let value = input_value(py, value, &socket_type, context)?;
    let socket = resolve_instance_socket(&instance.getattr("inputs")?, &socket_id)?;
    socket.setattr("default_value", value)
}

/// Connect `instance`'s shader output socket `surface` to `output`'s `Surface` input.
fn link_shader_group_output(
    links: &Bound<'_, PyAny>,
    instance: &Bound<'_, PyAny>,
    surface: &str,
    output: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let shader_out = resolve_instance_socket(&instance.getattr("outputs")?, surface)?;
    let surf_in = output.getattr("inputs")?.get_item("Surface")?;
    links.call_method1("new", (shader_out, surf_in))?;
    Ok(())
}

fn append_material_override_modifier(
    access: SessionAccess<'_, '_>,
    object_name: &str,
    material: &Bound<'_, PyAny>,
) -> result::Result<(), BlError> {
    use blr::types::nodes::NodeExt;

    let object = Object::from_name(access, object_name)?;
    let (tree, set_material) = single_node_geometry_tree(
        access,
        &format!("SimForgeSurface_{object_name}"),
        "GeometryNodeSetMaterial",
    )?;
    set_material.set_input(access, "Material", material.clone())?;
    object.add_geometry_nodes(access, &tree)?;
    Ok(())
}

fn resolve_surface_output(tree: &Bound<'_, PyAny>) -> PyResult<String> {
    let mut output = None;
    let mut output_ambiguous = false;
    for item in tree
        .getattr("interface")?
        .getattr("items_tree")?
        .try_iter()?
    {
        if let Some(identifier) = shader_output_identifier(&item?)? {
            output_ambiguous |= output.is_some();
            output.get_or_insert(identifier);
        }
    }
    match (output, output_ambiguous) {
        (Some(identifier), false) => Ok(identifier),
        _ => Err(PyValueError::new_err(
            "shader group must expose exactly one shader output",
        )),
    }
}

/// Return the socket identifier if `item` is a shader output socket in an interface tree.
fn shader_output_identifier(item: &Bound<'_, PyAny>) -> PyResult<Option<String>> {
    if py_str_attr(item, "item_type")? != "SOCKET" {
        return Ok(None);
    }
    if py_str_attr(item, "in_out")? != "OUTPUT" {
        return Ok(None);
    }
    if py_str_attr(item, "bl_socket_idname")? != "NodeSocketShader" {
        return Ok(None);
    }
    Ok(Some(py_str_attr(item, "identifier")?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_node_input_kind_binds_only_its_socket_types() {
        let socket_types = [
            "NodeSocketBool",
            "NodeSocketInt",
            "NodeSocketIntFactor",
            "NodeSocketFloat",
            "NodeSocketFloatDistance",
            "NodeSocketVector",
            "NodeSocketVectorXYZ",
            "NodeSocketColor",
            "NodeSocketMaterial",
            "NodeSocketObject",
            "NodeSocketGeometry",
        ];
        let input = |json: serde_json::Value| -> NodeInput {
            serde_json::from_value(json).expect("valid node input")
        };
        for (value, accepted) in [
            (
                serde_json::json!({"kind": "boolean", "value": true}),
                &["NodeSocketBool"][..],
            ),
            (
                serde_json::json!({"kind": "integer", "value": 1}),
                &["NodeSocketInt", "NodeSocketIntFactor"][..],
            ),
            (
                serde_json::json!({"kind": "request_seed"}),
                &["NodeSocketInt", "NodeSocketIntFactor"][..],
            ),
            (
                serde_json::json!({"kind": "float", "value": 0.5}),
                &["NodeSocketFloat", "NodeSocketFloatDistance"][..],
            ),
            (
                serde_json::json!({"kind": "seed", "stream": "s"}),
                &[
                    "NodeSocketInt",
                    "NodeSocketIntFactor",
                    "NodeSocketFloat",
                    "NodeSocketFloatDistance",
                ][..],
            ),
            (
                serde_json::json!({"kind": "vector", "value": [0.0, 0.0, 0.0]}),
                &["NodeSocketVector", "NodeSocketVectorXYZ"][..],
            ),
            (
                serde_json::json!({"kind": "color", "value": [0.0, 0.0, 0.0, 1.0]}),
                &["NodeSocketColor"][..],
            ),
            (
                serde_json::json!({"kind": "material", "value": "m"}),
                &["NodeSocketMaterial"][..],
            ),
            (
                serde_json::json!({"kind": "named_material", "value": "m"}),
                &["NodeSocketMaterial"][..],
            ),
            (
                serde_json::json!({"kind": "object", "value": "o"}),
                &["NodeSocketObject"][..],
            ),
        ] {
            let input = input(value);
            for socket_type in socket_types {
                assert_eq!(
                    input_compatible(&input, socket_type),
                    accepted.contains(&socket_type),
                    "{input:?} on {socket_type}"
                );
            }
        }
    }

    #[test]
    fn strict_versioned_extension_parses_and_rejects_unknown_fields() {
        let mut recipe = AssetRecipe::cube("r", [1.0; 3]);
        recipe.extensions.insert(
            OPERATIONS_EXTENSION.into(),
            serde_json::json!({"schema_version":2,"resources":{},"objects":{}}),
        );
        assert!(matches!(parse_operations(&recipe), Ok(Some(_))));
        recipe.extensions.insert(
            OPERATIONS_EXTENSION.into(),
            serde_json::json!({"schema_version":2,"wat":true}),
        );
        assert!(parse_operations(&recipe).is_err());
        recipe.extensions.insert(
            OPERATIONS_EXTENSION.into(),
            serde_json::json!({"schema_version":1,"resources":{},"objects":{}}),
        );
        assert!(matches!(
            parse_operations(&recipe),
            Err(error) if error.to_string().contains("schema version 1")
        ));
    }

    #[test]
    fn validates_resource_references_and_modifier_ranges() {
        let mut recipe = AssetRecipe::cube("r", [1.0; 3]);
        recipe.extensions.insert(OPERATIONS_EXTENSION.into(), serde_json::json!({"schema_version":2,"resources":{},"objects":{"r":{"modifiers":[{"kind":"decimate_collapse","ratio":2.0}]}}}));
        assert!(matches!(
            parse_operations(&recipe),
            Err(error) if error.to_string().contains("ratio")
        ));
    }

    fn integer_and_seed_inputs(value: i64) -> AssetRecipe {
        let mut recipe = AssetRecipe::cube("r", [1.0; 3]);
        recipe.extensions.insert(OPERATIONS_EXTENSION.into(), serde_json::json!({
            "schema_version": 2,
            "resources": {"lib": {"path": "lib.blend", "blake3": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "dependencies": []}},
            "materials": {"panel": {"kind": "shader_group", "resource": "lib", "group": "Panel", "inputs": {
                "Count": {"kind": "integer", "value": value}
            }}},
            "objects": {"r": {
                "modifiers": [{"kind": "geometry_nodes", "resource": "lib", "group": "G", "inputs": {
                    "Seed": {"kind": "request_seed"},
                    "Count": {"kind": "integer", "value": value}
                }}],
                "material": {"kind": "named", "material": "panel"}
            }}
        }));
        recipe
    }

    #[test]
    fn integer_inputs_must_fit_blender_integer_sockets() {
        for value in [i64::from(i32::MIN), 0, i64::from(i32::MAX)] {
            parse_operations(&integer_and_seed_inputs(value)).expect("i32 integer input");
        }
        for value in [i64::from(i32::MIN) - 1, i64::from(i32::MAX) + 1, i64::MAX] {
            let error = parse_operations(&integer_and_seed_inputs(value))
                .expect_err("integer input beyond i32 must be rejected");
            assert!(
                matches!(&error, Error::InvalidRecipe(message) if message.contains("32-bit")),
                "{error}"
            );
        }
    }

    #[test]
    fn request_seed_range_is_checked_without_blender() {
        let recipe = integer_and_seed_inputs(1);
        validate_request_seed(&recipe, Seed(0)).expect("seed zero fits");
        validate_request_seed(&recipe, Seed((1 << 31) - 1)).expect("2^31-1 fits");
        let error = validate_request_seed(&recipe, Seed(1 << 31))
            .expect_err("2^31 exceeds the integer socket");
        assert!(
            matches!(&error, Error::InvalidRecipe(message) if message.contains("2147483647")),
            "{error}"
        );
        // Without a request_seed input any seed is accepted.
        let plain = AssetRecipe::cube("r", [1.0; 3]);
        validate_request_seed(&plain, Seed(u64::MAX)).expect("no request_seed input");
    }

    #[test]
    fn input_closure_is_sorted_and_deduplicated() {
        let mut recipe = AssetRecipe::cube("r", [1.0; 3]);
        recipe.extensions.insert(OPERATIONS_EXTENSION.into(), serde_json::json!({"schema_version":2,"resources":{"b":{"path":"b.blend","blake3":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","dependencies":["z.png","a.png"]},"a":{"path":"a.blend","blake3":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","dependencies":["z.png"]}},"objects":{}}));
        assert!(matches!(
            input_files(&recipe),
            Ok(inputs) if inputs == [
                PathBuf::from("a.blend"),
                PathBuf::from("a.png"),
                PathBuf::from("b.blend"),
                PathBuf::from("z.png")
            ]
        ));
    }
}
