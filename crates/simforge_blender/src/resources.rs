//! Versioned, data-only Blender resource operations.
//!
//! This extension deliberately accepts Blender datablock references and typed values only. It
//! never evaluates recipe-provided Python or command text.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::path::{Path, PathBuf};

use blr::blr_sys::PyObjectBase;
use blr::blr_sys::bpy::types::{NodeGroupInput, NodeGroupOutput};
use blr::prelude::DecimateModifierMethods;
use blr::pyo3::types::PyAnyMethods;
use blr::pyo3::{Bound, IntoPyObject, Py, PyAny, PyResult, Python};
use blr::types::nodes::{NodeExt, NodeTreeExt, NodeTreeInterfaceExt, NodeTreeNewExt};
use blr::types::{
    GeometryNodeTree, Modifier_type, ModifierExt, NodeTree, NodesModifierExt, Object, ObjectExt,
};
use blr::{BlendProject, BlenderSession};
use serde::{Deserialize, Serialize};
use simforge_core::{AssetRecipe, Error, Result, Seed};

/// Recipe extension key for the Blender operations schema, currently version 1.
pub const OPERATIONS_EXTENSION: &str = "blender:operations";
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
/// Schema version 1 accepts only the fields shown here; unknown fields are rejected. Both maps
/// default to empty when omitted. Resource and dependency paths use the process working
/// directory for relative paths.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct BlenderOperations {
    /// Extension schema version. The only supported value is `1`.
    pub schema_version: u32,
    /// Named Blender files referenced by operations. Defaults to an empty map.
    #[serde(default)]
    pub resources: BTreeMap<String, BlendResource>,
    /// Operations keyed by recipe object name. Defaults to an empty map.
    #[serde(default)]
    pub objects: BTreeMap<String, ObjectOperations>,
}

impl BlenderOperations {
    /// Creates operations using schema version 1.
    ///
    /// This constructor does not validate the operations. Use [`validate`] to validate them as
    /// part of a recipe.
    #[must_use]
    pub fn new(
        resources: BTreeMap<String, BlendResource>,
        objects: BTreeMap<String, ObjectOperations>,
    ) -> Self {
        Self {
            schema_version: 1,
            resources,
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
/// geometry node group must expose a Geometry input as its first input socket.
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
/// booleans require their matching socket types. A material names a recipe material; an object
/// names a recipe object. Seed values accept integer or float sockets and derive a repeatable
/// value from the request seed and `stream`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
#[non_exhaustive]
pub enum NodeInput {
    /// Boolean value for a boolean socket.
    Boolean { value: bool },
    /// Signed integer value for an integer socket.
    Integer { value: i64 },
    /// Finite floating-point value for a float socket.
    Float { value: f64 },
    /// Three finite components for a vector socket.
    Vector { value: [f64; 3] },
    /// Four finite components for a color socket.
    Color { value: [f64; 4] },
    /// Name of a material in the recipe for a material socket.
    Material { value: String },
    /// Name of an object in the recipe for an object socket.
    Object { value: String },
    /// Nonempty deterministic seed stream name for an integer or float socket.
    Seed { stream: String },
}

/// Source for the final material assigned to a recipe object.
///
/// A shader group must expose exactly one shader output. Shader-group inputs cannot use material
/// values; other input values follow [`NodeInput`] socket compatibility rules.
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
#[allow(clippy::too_many_lines)] // Preserve digest, append, preflight, then ordered mutation in one operator.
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
    // Append each distinct requested datablock once and retain the returned Blender identity.
    let mut groups = BTreeMap::new();
    let mut materials = BTreeMap::new();
    for object_ops in operations.objects.values() {
        for modifier in &object_ops.modifiers {
            if let ModifierSpec::GeometryNodes {
                resource, group, ..
            } = modifier
            {
                let key = (resource.clone(), group.clone());
                if let std::collections::btree_map::Entry::Vacant(entry) = groups.entry(key) {
                    let path = &operations.resources[resource].path;
                    crate::blender_generator::disable_scripts_auto_execute(session)?;
                    let mut loaded = project
                        .append_node_groups(path, &[group.as_str()])
                        .map_err(backend)?;
                    let tree = loaded.pop().ok_or_else(|| {
                        Error::Backend(format!("BLR appended no node group {group:?}"))
                    })?;
                    let handle = session
                        .with_python(|access| Ok(tree.__pyo3_obj().clone_ref(access.raw_python())))
                        .map_err(backend)?;
                    entry.insert(handle);
                }
            }
        }
        if let Some(MaterialSource::Library { resource, material }) = &object_ops.material {
            let key = MaterialResourceKey::Library {
                resource: resource.clone(),
                material: material.clone(),
            };
            if let std::collections::btree_map::Entry::Vacant(entry) = materials.entry(key) {
                let path = &operations.resources[resource].path;
                crate::blender_generator::disable_scripts_auto_execute(session)?;
                let mut loaded = project
                    .append_materials(path, &[material.as_str()])
                    .map_err(backend)?;
                let mat = loaded.pop().ok_or_else(|| {
                    Error::Backend(format!("BLR appended no material {material:?}"))
                })?;
                let handle = session
                    .with_python(|access| Ok(mat.__pyo3_obj().clone_ref(access.raw_python())))
                    .map_err(backend)?;
                entry.insert(handle);
            }
        }
        if let Some(MaterialSource::ShaderGroup {
            resource, group, ..
        }) = &object_ops.material
        {
            let shader_key = MaterialResourceKey::ShaderGroup {
                resource: resource.clone(),
                group: group.clone(),
            };
            if let std::collections::btree_map::Entry::Vacant(entry) = materials.entry(shader_key) {
                let path = &operations.resources[resource].path;
                crate::blender_generator::disable_scripts_auto_execute(session)?;
                let mut loaded = project
                    .append_node_groups(path, &[group.as_str()])
                    .map_err(backend)?;
                let tree = loaded.pop().ok_or_else(|| {
                    Error::Backend(format!("BLR appended no shader group {group:?}"))
                })?;
                let handle = session
                    .with_python(|access| Ok(tree.__pyo3_obj().clone_ref(access.raw_python())))
                    .map_err(backend)?;
                entry.insert(handle);
            }
        }
    }

    session
        .with_python(|access| {
            let py = access.raw_python();
            let bpy = py.import("bpy")?;
            // Resolve every target, interface, socket type, and shader output before changing
            // modifier stacks or material slots.
            for (object_name, object_ops) in &operations.objects {
                let _object = bpy
                    .getattr("data")?
                    .getattr("objects")?
                    .get_item(object_name.as_str())?;
                for modifier in &object_ops.modifiers {
                    if let ModifierSpec::GeometryNodes {
                        resource,
                        group,
                        inputs,
                    } = modifier
                    {
                        let tree = groups
                            .get(&(resource.clone(), group.clone()))
                            .ok_or_else(|| {
                                blr::pyo3::exceptions::PyValueError::new_err(
                                    "appended geometry group identity missing",
                                )
                            })?
                            .bind(py);
                        if tree.getattr("bl_idname")?.extract::<String>()? != "GeometryNodeTree" {
                            return Err(blr::pyo3::exceptions::PyTypeError::new_err(format!(
                                "node group {group:?} is not a GeometryNodeTree"
                            ))
                            .into());
                        }
                        let interface = tree.getattr("interface")?;
                        validate_geometry_interface(&interface)?;
                        preflight_inputs(&interface, inputs, true)?;
                    }
                }
                if let Some(MaterialSource::ShaderGroup {
                    resource,
                    group,
                    inputs,
                }) = &object_ops.material
                {
                    let tree = materials
                        .get(&MaterialResourceKey::ShaderGroup {
                            resource: resource.clone(),
                            group: group.clone(),
                        })
                        .ok_or_else(|| {
                            blr::pyo3::exceptions::PyValueError::new_err(
                                "appended shader group identity missing",
                            )
                        })?
                        .bind(py);
                    if tree.getattr("bl_idname")?.extract::<String>()? != "ShaderNodeTree" {
                        return Err(blr::pyo3::exceptions::PyTypeError::new_err(format!(
                            "node group {group:?} is not a ShaderNodeTree"
                        ))
                        .into());
                    }
                    resolve_surface_output(tree)?;
                    preflight_inputs(&tree.getattr("interface")?, inputs, false)?;
                }
            }
            // Retain core material datablock identities before extension sources replace slots.
            let core_materials = capture_core_materials(&bpy, recipe)?;
            let context = ResourceApplyContext {
                groups: &groups,
                materials: &materials,
                core_materials: &core_materials,
                seed,
            };
            for (object_name, object_ops) in &operations.objects {
                let object = bpy
                    .getattr("data")?
                    .getattr("objects")?
                    .get_item(object_name)?;
                for spec in &object_ops.modifiers {
                    apply_modifier(access, py, object_name, spec, &context)?;
                }
                if let Some(source) = &object_ops.material {
                    apply_material(access, py, object_name, &object, source, &context)?;
                }
            }
            Ok(())
        })
        .map_err(backend)
}

fn preflight_inputs(
    interface: &Bound<'_, PyAny>,
    inputs: &BTreeMap<String, NodeInput>,
    allow_material_inputs: bool,
) -> PyResult<()> {
    for (key, value) in inputs {
        if matches!(value, NodeInput::Material { .. }) && !allow_material_inputs {
            return Err(blr::pyo3::exceptions::PyTypeError::new_err(
                "material inputs are supported only on geometry node groups",
            ));
        }
        let socket = resolve_interface_socket(interface, key)?;
        let socket_type: String = socket.getattr("bl_socket_idname")?.extract()?;
        if !input_compatible(value, &socket_type) {
            return Err(blr::pyo3::exceptions::PyTypeError::new_err(format!(
                "input {key:?} value type is incompatible with {socket_type}"
            )));
        }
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
        let mut identity = None;
        for object_spec in &recipe.objects {
            if object_spec.material.as_deref() == Some(material_id.as_str()) {
                let material = objects
                    .get_item(object_spec.name.as_str())?
                    .getattr("active_material")?;
                if !material.is_none() {
                    identity = Some(material.unbind());
                    break;
                }
            }
        }
        let identity = if let Some(identity) = identity {
            identity
        } else {
            let material = bpy
                .getattr("data")?
                .getattr("materials")?
                .call_method1("new", (format!("SimForgeInputMaterial_{material_id}"),))?;
            material.setattr("diffuse_color", definition.base_color)?;
            material.setattr("use_nodes", true)?;
            let sockets = material
                .getattr("node_tree")?
                .getattr("nodes")?
                .get_item("Principled BSDF")?
                .getattr("inputs")?;
            sockets
                .get_item("Base Color")?
                .setattr("default_value", definition.base_color)?;
            sockets
                .get_item("Metallic")?
                .setattr("default_value", definition.metallic)?;
            sockets
                .get_item("Roughness")?
                .setattr("default_value", definition.roughness)?;
            material.unbind()
        };
        captured.insert(material_id.clone(), identity);
    }
    Ok(captured)
}

fn validate_geometry_interface(interface: &Bound<'_, PyAny>) -> PyResult<()> {
    for item in interface.getattr("items_tree")?.try_iter()? {
        let item = item?;
        if item.getattr("item_type")?.extract::<String>()? != "SOCKET"
            || item.getattr("in_out")?.extract::<String>()? != "INPUT"
        {
            continue;
        }
        let socket_type: String = item.getattr("bl_socket_idname")?.extract()?;
        if socket_type != "NodeSocketGeometry" {
            return Err(blr::pyo3::exceptions::PyValueError::new_err(
                "geometry node group must expose Geometry as its first input socket",
            ));
        }
        return Ok(());
    }
    Err(blr::pyo3::exceptions::PyValueError::new_err(
        "geometry node group has no Geometry input socket",
    ))
}

fn validate_operations(recipe: &AssetRecipe, operations: &BlenderOperations) -> Result<()> {
    if operations.schema_version != 1 {
        return Err(invalid(format!(
            "unsupported Blender operations schema version {}",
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
    }
    for ops in operations.objects.values() {
        for modifier in &ops.modifiers {
            match modifier {
                ModifierSpec::GeometryNodes {
                    resource,
                    group,
                    inputs,
                } => {
                    require_resource(operations, resource)?;
                    nonempty(group, "node group")?;
                    validate_inputs(inputs, recipe, &object_names)?;
                }
                ModifierSpec::Triangulate => {}
                ModifierSpec::DecimateCollapse { ratio }
                    if ratio.is_finite() && (0.0..=1.0).contains(ratio) => {}
                ModifierSpec::DecimateCollapse { .. } => {
                    return Err(invalid(
                        "DecimateCollapse ratio must be finite and in [0, 1]",
                    ));
                }
                ModifierSpec::DecimateUnsubdivide { iterations } if *iterations > 0 => {}
                ModifierSpec::DecimateUnsubdivide { .. } => {
                    return Err(invalid("DecimateUnsubdivide iterations must be positive"));
                }
                ModifierSpec::DecimatePlanar { angle_limit }
                    if angle_limit.is_finite()
                        && (0.0..=std::f64::consts::PI).contains(angle_limit) => {}
                ModifierSpec::DecimatePlanar { .. } => {
                    return Err(invalid(
                        "DecimatePlanar angle_limit must be finite and in [0, pi]",
                    ));
                }
            }
        }
        if let Some(source) = &ops.material {
            match source {
                MaterialSource::Library { resource, material } => {
                    require_resource(operations, resource)?;
                    nonempty(material, "material")?;
                }
                MaterialSource::ShaderGroup {
                    resource,
                    group,
                    inputs,
                } => {
                    require_resource(operations, resource)?;
                    nonempty(group, "shader group")?;
                    validate_inputs(inputs, recipe, &object_names)?;
                }
            }
        }
    }
    Ok(())
}

fn validate_inputs(
    inputs: &BTreeMap<String, NodeInput>,
    recipe: &AssetRecipe,
    objects: &BTreeSet<&str>,
) -> Result<()> {
    for (key, input) in inputs {
        nonempty(key, "node input key")?;
        match input {
            NodeInput::Float { value } if !value.is_finite() => {
                return Err(invalid("node float input must be finite"));
            }
            NodeInput::Vector { value } if value.iter().any(|v| !v.is_finite()) => {
                return Err(invalid("node vector input must be finite"));
            }
            NodeInput::Color { value } if value.iter().any(|v| !v.is_finite()) => {
                return Err(invalid("node color input must be finite"));
            }
            NodeInput::Material { value } if !recipe.materials.contains_key(value) => {
                return Err(invalid(format!(
                    "node input references missing recipe material {value:?}"
                )));
            }
            NodeInput::Object { value } if !objects.contains(value.as_str()) => {
                return Err(invalid(format!(
                    "node input references missing recipe object {value:?}"
                )));
            }
            NodeInput::Seed { stream } => nonempty(stream, "seed stream")?,
            _ => {}
        }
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
    use std::io::Read;

    let path = resolve(&resource.path);
    let metadata = std::fs::metadata(&path)?;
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
    let mut file = File::open(&path)?;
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
    if hasher.finalize().to_hex().as_str() != resource.blake3.to_ascii_lowercase() {
        return Err(invalid(format!(
            "Blender resource digest mismatch: {}",
            path.display()
        )));
    }
    Ok(())
}

fn resolve(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_owned()
    } else {
        std::env::current_dir().unwrap_or_default().join(path)
    }
}
fn invalid(message: impl Into<String>) -> Error {
    Error::InvalidRecipe(message.into())
}
fn backend(error: impl std::fmt::Display) -> Error {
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
    seed: Seed,
}

fn apply_modifier(
    access: blr::runtime::SessionAccess<'_, '_>,
    py: Python<'_>,
    object_name: &str,
    spec: &ModifierSpec,
    context: &ResourceApplyContext<'_>,
) -> std::result::Result<(), blr::error::BlError> {
    let object_handle = Object::from_name(access, object_name).map_err(|error| {
        blr::error::BlError::ValueError(format!("resolve modifier target: {error}"))
    })?;
    match spec {
        ModifierSpec::Triangulate => {
            object_handle.add_modifier(access, Modifier_type::Triangulate)?;
        }
        ModifierSpec::DecimateCollapse { ratio } => {
            let modifier = object_handle
                .add_modifier(access, Modifier_type::Decimate)?
                .as_decimate(access)?;
            modifier.set_decimate_type(
                py,
                &blr::blr_sys::bpy::types::DecimateModifier_decimate_type::Collapse,
            )?;
            modifier.set_ratio(py, *ratio)?;
        }
        ModifierSpec::DecimateUnsubdivide { iterations } => {
            let modifier = object_handle
                .add_modifier(access, Modifier_type::Decimate)?
                .as_decimate(access)?;
            modifier.set_decimate_type(
                py,
                &blr::blr_sys::bpy::types::DecimateModifier_decimate_type::Unsubdiv,
            )?;
            modifier.set_iterations(py, i64::from(*iterations))?;
        }
        ModifierSpec::DecimatePlanar { angle_limit } => {
            let modifier = object_handle
                .add_modifier(access, Modifier_type::Decimate)?
                .as_decimate(access)?;
            modifier.set_decimate_type(
                py,
                &blr::blr_sys::bpy::types::DecimateModifier_decimate_type::Dissolve,
            )?;
            modifier.set_angle_limit(py, *angle_limit)?;
        }
        ModifierSpec::GeometryNodes {
            resource,
            group,
            inputs,
        } => {
            let tree = context
                .groups
                .get(&(resource.clone(), group.clone()))
                .ok_or_else(|| {
                    blr::pyo3::exceptions::PyValueError::new_err(
                        "appended geometry group identity missing",
                    )
                })?;
            let node_tree: NodeTree = tree.bind(py).extract()?;
            let geometry_tree = node_tree.downcast::<GeometryNodeTree>(py)?;
            let modifier = object_handle
                .add_geometry_nodes(access, &geometry_tree)
                .map_err(|error| {
                    blr::error::BlError::ValueError(format!("attach geometry nodes: {error}"))
                })?;
            let interface = tree.bind(py).getattr("interface")?;
            for (key, value) in inputs {
                let item = resolve_interface_socket(&interface, key)?;
                let ident: String = item.getattr("identifier")?.extract()?;
                let socket_type: String = item.getattr("bl_socket_idname")?.extract()?;
                let value = input_value(
                    py,
                    value,
                    &socket_type,
                    context.core_materials,
                    context.seed,
                )?;
                if identifier_collides_with_display_name(&interface, &ident)? {
                    // BLR's name-first convenience setter cannot express this rare collision;
                    // write the exact stable identifier property directly.
                    modifier
                        .__pyo3_obj()
                        .bind(py)
                        .getattr("properties")?
                        .getattr("inputs")?
                        .getattr(ident.as_str())?
                        .setattr("value", value)?;
                } else {
                    modifier.set_input(access, &ident, value).map_err(|error| {
                        blr::error::BlError::ValueError(format!(
                            "set geometry node input {ident:?}: {error}"
                        ))
                    })?;
                }
            }
        }
    }
    Ok(())
}

fn resolve_interface_socket<'py>(
    interface: &Bound<'py, PyAny>,
    key: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let items = interface.getattr("items_tree")?;
    let mut by_id = None;
    let mut name_hit = None;
    let mut name_ambiguous = false;
    for item in items.try_iter()? {
        let item = item?;
        if item.getattr("item_type")?.extract::<String>()? != "SOCKET"
            || item.getattr("in_out")?.extract::<String>()? != "INPUT"
        {
            continue;
        }
        let name: String = item.getattr("name")?.extract()?;
        let identifier: String = item.getattr("identifier")?.extract()?;
        if identifier == key {
            by_id = Some(item.clone());
        }
        if name == key {
            name_ambiguous |= name_hit.is_some();
            name_hit = Some(item);
        }
    }
    // Identifiers are the portable stable key. Only fall back to a unique display alias.
    if let Some(hit) = by_id {
        return Ok(hit);
    }
    if name_ambiguous {
        return Err(blr::pyo3::exceptions::PyValueError::new_err(format!(
            "ambiguous node input display name {key:?}; use identifier"
        )));
    }
    name_hit.ok_or_else(|| {
        blr::pyo3::exceptions::PyValueError::new_err(format!("unknown node input {key:?}"))
    })
}

fn identifier_collides_with_display_name(
    interface: &Bound<'_, PyAny>,
    identifier: &str,
) -> PyResult<bool> {
    for item in interface.getattr("items_tree")?.try_iter()? {
        let item = item?;
        if item.getattr("item_type")?.extract::<String>()? == "SOCKET"
            && item.getattr("in_out")?.extract::<String>()? == "INPUT"
            && item.getattr("name")?.extract::<String>()? == identifier
            && item.getattr("identifier")?.extract::<String>()? != identifier
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn resolve_instance_socket<'py>(
    sockets: &Bound<'py, PyAny>,
    identifier: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let mut found = None;
    for socket in sockets.try_iter()? {
        let socket = socket?;
        if socket.getattr("identifier")?.extract::<String>()? == identifier {
            if found.is_some() {
                return Err(blr::pyo3::exceptions::PyValueError::new_err(format!(
                    "node instance has duplicate socket identifier {identifier:?}"
                )));
            }
            found = Some(socket);
        }
    }
    found.ok_or_else(|| {
        blr::pyo3::exceptions::PyValueError::new_err(format!(
            "node instance has no socket identifier {identifier:?}"
        ))
    })
}

fn input_value<'py>(
    py: Python<'py>,
    input: &NodeInput,
    socket_type: &str,
    core_materials: &BTreeMap<String, Py<PyAny>>,
    seed: Seed,
) -> PyResult<Bound<'py, PyAny>> {
    use NodeInput as I;
    let compatible = input_compatible(input, socket_type);
    if !compatible {
        return Err(blr::pyo3::exceptions::PyTypeError::new_err(format!(
            "input value type is incompatible with {socket_type}"
        )));
    }
    match input {
        I::Boolean { value } => Ok(blr::pyo3::types::PyBool::new(py, *value)
            .to_owned()
            .into_any()),
        I::Integer { value } => Ok((*value).into_pyobject(py)?.into_any()),
        I::Float { value } => Ok((*value).into_pyobject(py)?.into_any()),
        I::Vector { value } => Ok((*value).into_pyobject(py)?.into_any()),
        I::Color { value } => Ok((*value).into_pyobject(py)?.into_any()),
        I::Material { value } => {
            let material = core_materials.get(value).ok_or_else(|| {
                blr::pyo3::exceptions::PyValueError::new_err(format!(
                    "core recipe material identity {value:?} was not captured"
                ))
            })?;
            Ok(material.bind(py).clone())
        }
        I::Object { value } => Ok(py
            .import("bpy")?
            .getattr("data")?
            .getattr("objects")?
            .get_item(value.as_str())?),
        I::Seed { stream } => {
            let derived = seed.derive(stream, 0);
            if socket_type.starts_with("NodeSocketInt") {
                Ok((derived.0 & i64::MAX as u64).into_pyobject(py)?.into_any())
            } else {
                Ok(derived
                    .unit_f64("blender:operations", 0)
                    .into_pyobject(py)?
                    .into_any())
            }
        }
    }
}

fn input_compatible(input: &NodeInput, socket_type: &str) -> bool {
    use NodeInput as I;
    match input {
        I::Boolean { .. } => socket_type == "NodeSocketBool",
        I::Integer { .. } => socket_type.starts_with("NodeSocketInt"),
        I::Float { .. } => socket_type.starts_with("NodeSocketFloat"),
        I::Seed { .. } => {
            socket_type.starts_with("NodeSocketInt") || socket_type.starts_with("NodeSocketFloat")
        }
        I::Vector { .. } => socket_type.starts_with("NodeSocketVector"),
        I::Color { .. } => socket_type == "NodeSocketColor",
        I::Material { .. } => socket_type == "NodeSocketMaterial",
        I::Object { .. } => socket_type == "NodeSocketObject",
    }
}

fn apply_material(
    access: blr::runtime::SessionAccess<'_, '_>,
    py: Python<'_>,
    object_name: &str,
    object: &Bound<'_, PyAny>,
    source: &MaterialSource,
    context: &ResourceApplyContext<'_>,
) -> PyResult<()> {
    let bpy = py.import("bpy")?;
    let material = match source {
        MaterialSource::Library { resource, material } => context
            .materials
            .get(&MaterialResourceKey::Library {
                resource: resource.clone(),
                material: material.clone(),
            })
            .ok_or_else(|| {
                blr::pyo3::exceptions::PyValueError::new_err("appended material identity missing")
            })?
            .bind(py)
            .clone(),
        MaterialSource::ShaderGroup {
            resource,
            group,
            inputs,
        } => {
            let key = MaterialResourceKey::ShaderGroup {
                resource: resource.clone(),
                group: group.clone(),
            };
            let shader_tree = context
                .materials
                .get(&key)
                .ok_or_else(|| {
                    blr::pyo3::exceptions::PyValueError::new_err(
                        "appended shader group identity missing",
                    )
                })?
                .bind(py);
            let mat = bpy
                .getattr("data")?
                .getattr("materials")?
                .call_method1("new", ("SimForgeShaderGroup",))?;
            mat.setattr("use_nodes", true)?;
            let tree = mat.getattr("node_tree")?;
            let nodes = tree.getattr("nodes")?;
            let links = tree.getattr("links")?;
            let output = nodes.get_item("Material Output")?;
            let surface = resolve_surface_output(shader_tree)?;
            let instance = nodes.call_method1("new", ("ShaderNodeGroup",))?;
            instance.setattr("node_tree", shader_tree)?;
            for (input_key, value) in inputs {
                let interface = shader_tree.getattr("interface")?;
                let item = resolve_interface_socket(&interface, input_key)?;
                let socket_id: String = item.getattr("identifier")?.extract()?;
                let socket_type: String = item.getattr("bl_socket_idname")?.extract()?;
                let value = input_value(
                    py,
                    value,
                    &socket_type,
                    context.core_materials,
                    context.seed,
                )?;
                let socket = resolve_instance_socket(&instance.getattr("inputs")?, &socket_id)?;
                socket.setattr("default_value", value)?;
            }
            let shader_out = resolve_instance_socket(&instance.getattr("outputs")?, &surface)?;
            let surf_in = output.getattr("inputs")?.get_item("Surface")?;
            links.call_method1("new", (shader_out, surf_in))?;
            mat
        }
    };
    // Clear existing slots, then retain and append the exact returned library/material identity.
    let slots = object.getattr("data")?.getattr("materials")?;
    slots.call_method0("clear")?;
    slots.call_method1("append", (&material,))?;
    append_material_override_modifier(access, object_name, &material)?;
    Ok(())
}

fn append_material_override_modifier(
    access: blr::runtime::SessionAccess<'_, '_>,
    object_name: &str,
    material: &Bound<'_, PyAny>,
) -> std::result::Result<(), blr::error::BlError> {
    let object = Object::from_name(access, object_name)?;
    let tree = GeometryNodeTree::new(access, &format!("SimForgeSurface_{object_name}"))?;
    let interface = tree
        .group_interface(access)?
        .ok_or_else(|| blr::error::BlError::ValueError("geometry group has no interface".into()))?;
    interface.add_geometry_io(access)?;

    let group_input = tree.add_node::<NodeGroupInput>(access)?;
    let set_material = tree.add_node_by_name(access, "GeometryNodeSetMaterial")?;
    let group_output = tree.add_node::<NodeGroupOutput>(access)?;
    tree.link(access, &group_input, "Geometry", &set_material, "Geometry")?;
    tree.link(access, &set_material, "Geometry", &group_output, "Geometry")?;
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
        let item = item?;
        if item.getattr("item_type")?.extract::<String>()? == "SOCKET"
            && item.getattr("in_out")?.extract::<String>()? == "OUTPUT"
            && item.getattr("bl_socket_idname")?.extract::<String>()? == "NodeSocketShader"
        {
            let identifier = item.getattr("identifier")?.extract::<String>()?;
            output_ambiguous |= output.is_some();
            output.get_or_insert(identifier);
        }
    }
    match (output, output_ambiguous) {
        (Some(identifier), false) => Ok(identifier),
        _ => Err(blr::pyo3::exceptions::PyValueError::new_err(
            "shader group must expose exactly one shader output",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strict_versioned_extension_parses_and_rejects_unknown_fields() {
        let mut recipe = AssetRecipe::cube("r", [1.0; 3]);
        recipe.extensions.insert(
            OPERATIONS_EXTENSION.into(),
            serde_json::json!({"schema_version":1,"resources":{},"objects":{}}),
        );
        assert!(matches!(parse_operations(&recipe), Ok(Some(_))));
        recipe.extensions.insert(
            OPERATIONS_EXTENSION.into(),
            serde_json::json!({"schema_version":1,"wat":true}),
        );
        assert!(parse_operations(&recipe).is_err());
    }

    #[test]
    fn validates_resource_references_and_modifier_ranges() {
        let mut recipe = AssetRecipe::cube("r", [1.0; 3]);
        recipe.extensions.insert(OPERATIONS_EXTENSION.into(), serde_json::json!({"schema_version":1,"resources":{},"objects":{"r":{"modifiers":[{"kind":"decimate_collapse","ratio":2.0}]}}}));
        assert!(matches!(
            parse_operations(&recipe),
            Err(error) if error.to_string().contains("ratio")
        ));
    }

    #[test]
    fn input_closure_is_sorted_and_deduplicated() {
        let mut recipe = AssetRecipe::cube("r", [1.0; 3]);
        recipe.extensions.insert(OPERATIONS_EXTENSION.into(), serde_json::json!({"schema_version":1,"resources":{"b":{"path":"b.blend","blake3":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","dependencies":["z.png","a.png"]},"a":{"path":"a.blend","blake3":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","dependencies":["z.png"]}},"objects":{}}));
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
