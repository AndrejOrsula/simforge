//! Bounded Cycles CPU texture baking for the `blender:bake` recipe extension.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use blr::BlenderSession;
use blr::pyo3;
use blr::pyo3::prelude::*;
use blr::pyo3::types::{PyDict, PyList};
use serde::Deserialize;
use simforge_core::{AssetRecipe, Error, GenerationRequest, ProducedArtifact, Result};

/// Recipe extension key for the schema-1 Cycles CPU texture-bake request.
///
/// Its value is an object with `schema_version`, `resolution`, `samples`,
/// `margin`, and `maps` fields, as described by [`BakeSpec`].
pub const BAKE_EXTENSION: &str = "blender:bake";
const MAX_RESOLUTION: u32 = 4096;
const MAX_SAMPLES: u32 = 4096;

/// A material channel that can be baked to a PNG texture.
///
/// The serialized values are `BaseColor`, `Roughness`, and `Normal`.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum BakeMap {
    /// Base color, baked from the diffuse color pass and saved as sRGB.
    BaseColor,
    /// Roughness, saved as Non-Color data.
    Roughness,
    /// Tangent-space normal, saved as Non-Color data.
    Normal,
}

impl BakeMap {
    fn slug(self) -> &'static str {
        match self {
            Self::BaseColor => "base_color",
            Self::Roughness => "roughness",
            Self::Normal => "normal",
        }
    }
}

/// Schema-1 request for the `blender:bake` recipe extension.
///
/// The extension value must be an object containing exactly these fields.
/// Resolution is square and ranges from 16 through 4096 pixels per side;
/// samples range from 1 through 4096. `margin` is the bake margin in pixels
/// and must be less than half the resolution. `maps` must be nonempty and
/// contain no duplicate channels. Each requested channel is baked for every
/// recipe object, preserving the listed order. Unknown fields and schema
/// versions other than 1 are rejected.
#[non_exhaustive]
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BakeSpec {
    /// Extension schema version; currently must be `1`.
    pub schema_version: u32,
    /// Width and height of each square output texture, in pixels (16–4096).
    pub resolution: u32,
    /// Cycles CPU bake samples (1–4096).
    pub samples: u32,
    /// Bake margin in pixels; must be strictly less than half `resolution`.
    pub margin: u32,
    /// Nonempty, duplicate-free ordered list of channels to bake for each object.
    pub maps: Vec<BakeMap>,
}

impl BakeSpec {
    /// Create a schema-1 bake request without validating its values.
    ///
    /// Use [`parse_bake`] to validate a request stored in a recipe extension.
    #[must_use]
    pub fn new(resolution: u32, samples: u32, margin: u32, maps: Vec<BakeMap>) -> Self {
        Self {
            schema_version: 1,
            resolution,
            samples,
            margin,
            maps,
        }
    }
}

/// Image artifacts and manifest metadata produced by a bake request.
///
/// Textures are written beneath `textures/` as
/// `object_<zero-padded object index>_<map slug>.png`, in recipe-object and
/// requested-map order. Metadata records `blender_bake_engine=cycles_cpu`,
/// schema version `1`, the decimal resolution, samples and pixel margin, and
/// the comma-separated map slugs under the `blender_bake_*` keys.
#[non_exhaustive]
#[derive(Clone, Debug, Default)]
pub struct BakeOutput {
    /// Produced texture artifacts; each output object/channel pair contributes
    /// one PNG artifact.
    pub artifacts: Vec<ProducedArtifact>,
    /// String-valued `blender_bake_engine`, `blender_bake_schema_version`,
    /// `blender_bake_resolution`, `blender_bake_samples`,
    /// `blender_bake_margin`, and `blender_bake_maps` entries. Map slugs are
    /// `base_color`, `roughness`, or `normal`.
    pub metadata: BTreeMap<String, String>,
}

struct MaterialPlan {
    principled: Py<PyAny>,
}

struct PreparedObject {
    materials: Vec<Py<PyAny>>,
    plans: Vec<MaterialPlan>,
}

/// Parse and validate the optional Blender bake extension.
///
/// # Errors
///
/// Returns [`Error::InvalidRecipe`] when the extension is malformed, uses an
/// unsupported schema, or contains values outside the bake limits.
pub fn parse_bake(recipe: &AssetRecipe) -> Result<Option<BakeSpec>> {
    let Some(value) = recipe.extensions.get(BAKE_EXTENSION) else {
        return Ok(None);
    };
    let spec: BakeSpec = serde_json::from_value(value.clone()).map_err(|error| {
        Error::InvalidRecipe(format!("invalid {BAKE_EXTENSION} extension: {error}"))
    })?;
    if spec.schema_version != 1 {
        return Err(invalid(format!(
            "unsupported {BAKE_EXTENSION} schema version {}",
            spec.schema_version
        )));
    }
    if !(16..=MAX_RESOLUTION).contains(&spec.resolution) {
        return Err(invalid(format!(
            "bake resolution must be in 16..={MAX_RESOLUTION}"
        )));
    }
    if !(1..=MAX_SAMPLES).contains(&spec.samples) {
        return Err(invalid(format!(
            "bake samples must be in 1..={MAX_SAMPLES}"
        )));
    }
    if u64::from(spec.margin) * 2 >= u64::from(spec.resolution) {
        return Err(invalid("bake margin must be less than half the resolution"));
    }
    if spec.maps.is_empty() {
        return Err(invalid("bake maps must not be empty"));
    }
    let mut unique = BTreeSet::new();
    if spec.maps.iter().any(|map| !unique.insert(*map)) {
        return Err(invalid("bake maps must be unique"));
    }
    Ok(Some(spec))
}

fn source_materials_for_request(
    bpy: &Bound<'_, PyAny>,
    request: &GenerationRequest<'_>,
) -> PyResult<Vec<Vec<Py<PyAny>>>> {
    let objects = bpy.getattr("data")?.getattr("objects")?;
    let mut all = Vec::with_capacity(request.recipe.objects.len());
    for object_spec in &request.recipe.objects {
        let object = objects.get_item(object_spec.name.as_str())?;
        if object.getattr("type")?.extract::<String>()? != "MESH" {
            return Err(pyo3::exceptions::PyValueError::new_err(format!(
                "baking object {:?} is not a mesh",
                object_spec.name
            )));
        }
        let slots = object.getattr("data")?.getattr("materials")?;
        all.push(
            (0..slots.len()?)
                .map(|index| slots.get_item(index).map(Bound::unbind))
                .collect::<PyResult<Vec<_>>>()?,
        );
    }
    Ok(all)
}

fn resolve_active_principled<'py>(
    material: &Bound<'py, PyAny>,
    depth: usize,
) -> PyResult<Bound<'py, PyAny>> {
    let tree = material.getattr("node_tree")?;
    let nodes = tree.getattr("nodes")?;
    let mut outputs = Vec::new();
    for node in nodes.try_iter()? {
        let node = node?;
        if node.getattr("type")?.extract::<String>()? == "OUTPUT_MATERIAL"
            && node.getattr("is_active_output")?.extract::<bool>()?
        {
            outputs.push(node);
        }
    }
    if outputs.len() != 1 {
        return Err(pyo3::exceptions::PyValueError::new_err(format!(
            "bake requires exactly one active Material Output, found {}",
            outputs.len()
        )));
    }
    let surface = outputs[0].getattr("inputs")?.get_item("Surface")?;
    let links = surface.getattr("links")?;
    if links.len()? != 1 {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "active Material Output Surface must have exactly one shader link",
        ));
    }
    let link = links.get_item(0)?;
    resolve_principled_node(
        &link.getattr("from_node")?,
        &link.getattr("from_socket")?,
        depth,
    )
}

fn resolve_principled_node<'py>(
    node: &Bound<'py, PyAny>,
    output_socket: &Bound<'py, PyAny>,
    depth: usize,
) -> PyResult<Bound<'py, PyAny>> {
    if depth > 32 {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "bake shader-group nesting exceeds 32 levels",
        ));
    }
    match node.getattr("type")?.extract::<String>()?.as_str() {
        "BSDF_PRINCIPLED" => Ok(node.clone()),
        "GROUP" => {
            let tree = node.getattr("node_tree")?;
            let mut outputs = Vec::new();
            for candidate in tree.getattr("nodes")?.try_iter()? {
                let candidate = candidate?;
                if candidate.getattr("type")?.extract::<String>()? == "GROUP_OUTPUT"
                    && candidate.getattr("is_active_output")?.extract::<bool>()?
                {
                    outputs.push(candidate);
                }
            }
            if outputs.len() != 1 {
                return Err(pyo3::exceptions::PyValueError::new_err(format!(
                    "active shader group must have one active Group Output, found {}",
                    outputs.len()
                )));
            }
            let output_id: String = output_socket.getattr("identifier")?.extract()?;
            let output_name: String = output_socket.getattr("name")?.extract()?;
            let mut matching_inputs = Vec::new();
            for input in outputs[0].getattr("inputs")?.try_iter()? {
                let input = input?;
                let identifier: String = input.getattr("identifier")?.extract()?;
                let name: String = input.getattr("name")?.extract()?;
                if identifier == output_id || name == output_name {
                    matching_inputs.push(input);
                }
            }
            if matching_inputs.len() != 1 {
                return Err(pyo3::exceptions::PyValueError::new_err(format!(
                    "shader group output socket {output_name:?} is ambiguous or missing",
                )));
            }
            let links = matching_inputs[0].getattr("links")?;
            if links.len()? != 1 {
                return Err(pyo3::exceptions::PyValueError::new_err(
                    "active shader group output must have exactly one shader link",
                ));
            }
            let link = links.get_item(0)?;
            resolve_principled_node(
                &link.getattr("from_node")?,
                &link.getattr("from_socket")?,
                depth + 1,
            )
        }
        kind => Err(pyo3::exceptions::PyValueError::new_err(format!(
            "unsupported active bake surface node {kind:?}; only a Principled BSDF or nested shader groups ending in one Principled BSDF are supported",
        ))),
    }
}

fn validate_principled_links(principled: &Bound<'_, PyAny>, maps: &[BakeMap]) -> PyResult<()> {
    let has = |map| maps.contains(&map);
    for socket in principled.getattr("inputs")?.try_iter()? {
        let socket = socket?;
        if !socket.getattr("is_linked")?.extract::<bool>()? {
            continue;
        }
        let name: String = socket.getattr("name")?.extract()?;
        let baked = match name.as_str() {
            "Base Color" => has(BakeMap::BaseColor),
            "Roughness" => has(BakeMap::Roughness),
            "Normal" => has(BakeMap::Normal),
            _ => false,
        };
        if !baked {
            return Err(pyo3::exceptions::PyValueError::new_err(format!(
                "linked Principled input {name:?} is not replaced by a requested bake map",
            )));
        }
    }
    Ok(())
}

fn wire_delivery_material(
    py: Python<'_>,
    material: &Bound<'_, PyAny>,
    source_principled: &Bound<'_, PyAny>,
    base: Option<&Py<PyAny>>,
    roughness: Option<&Py<PyAny>>,
    normal: Option<&Py<PyAny>>,
) -> PyResult<()> {
    let tree = material.getattr("node_tree")?;
    let nodes = tree.getattr("nodes")?;
    let links = tree.getattr("links")?;
    let output = active_material_output(&nodes)?;
    let surface = output.getattr("inputs")?.get_item("Surface")?;
    let delivery_shader = nodes.call_method1("new", ("ShaderNodeBsdfPrincipled",))?;
    let delivery_inputs = delivery_shader.getattr("inputs")?;
    for input in source_principled.getattr("inputs")?.try_iter()? {
        let input = input?;
        let name: String = input.getattr("name")?.extract()?;
        if let Ok(destination) = delivery_inputs.get_item(name.as_str()) {
            destination.setattr("default_value", input.getattr("default_value")?)?;
        }
    }
    if let Some(image) = base {
        let texture = delivery_texture(py, &nodes, image, "sRGB")?;
        links.call_method1(
            "new",
            (
                texture.getattr("outputs")?.get_item("Color")?,
                delivery_inputs.get_item("Base Color")?,
            ),
        )?;
    }
    if let Some(image) = roughness {
        let texture = delivery_texture(py, &nodes, image, "Non-Color")?;
        links.call_method1(
            "new",
            (
                texture.getattr("outputs")?.get_item("Color")?,
                delivery_inputs.get_item("Roughness")?,
            ),
        )?;
    }
    if let Some(image) = normal {
        let texture = delivery_texture(py, &nodes, image, "Non-Color")?;
        let normal_map = nodes.call_method1("new", ("ShaderNodeNormalMap",))?;
        links.call_method1(
            "new",
            (
                texture.getattr("outputs")?.get_item("Color")?,
                normal_map.getattr("inputs")?.get_item("Color")?,
            ),
        )?;
        links.call_method1(
            "new",
            (
                normal_map.getattr("outputs")?.get_item("Normal")?,
                delivery_inputs.get_item("Normal")?,
            ),
        )?;
    }
    let existing_links = surface
        .getattr("links")?
        .try_iter()?
        .collect::<PyResult<Vec<_>>>()?;
    for link in existing_links {
        links.call_method1("remove", (link,))?;
    }
    links.call_method1(
        "new",
        (
            delivery_shader.getattr("outputs")?.get_item("BSDF")?,
            surface,
        ),
    )?;
    Ok(())
}

fn delivery_texture<'py>(
    py: Python<'py>,
    nodes: &Bound<'py, PyAny>,
    image: &Py<PyAny>,
    colorspace: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let texture = nodes.call_method1("new", ("ShaderNodeTexImage",))?;
    texture.setattr("image", image.bind(py))?;
    texture
        .getattr("image")?
        .getattr("colorspace_settings")?
        .setattr("name", colorspace)?;
    Ok(texture)
}

fn active_material_output<'py>(nodes: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let mut outputs = Vec::new();
    for node in nodes.try_iter()? {
        let node = node?;
        if node.getattr("type")?.extract::<String>()? == "OUTPUT_MATERIAL"
            && node.getattr("is_active_output")?.extract::<bool>()?
        {
            outputs.push(node);
        }
    }
    if outputs.len() != 1 {
        return Err(pyo3::exceptions::PyValueError::new_err(format!(
            "baked material requires one active Material Output, found {}",
            outputs.len()
        )));
    }
    Ok(outputs.remove(0))
}

// Keep Blender selection, realization, UV creation, and material checks in one
// ordered pass because each step operates on the same active scene state.
#[allow(clippy::too_many_lines)]
fn realize_and_preflight(
    py: Python<'_>,
    bpy: &Bound<'_, PyAny>,
    request: &GenerationRequest<'_>,
    spec: &BakeSpec,
    source_materials: &[Vec<Py<PyAny>>],
) -> PyResult<Vec<PreparedObject>> {
    let context = bpy.getattr("context")?;
    let objects = bpy.getattr("data")?.getattr("objects")?;
    let mut prepared = Vec::with_capacity(request.recipe.objects.len());
    for (object_index, object_spec) in request.recipe.objects.iter().enumerate() {
        let object = objects.get_item(object_spec.name.as_str())?;
        if object.getattr("type")?.extract::<String>()? != "MESH" {
            return Err(pyo3::exceptions::PyValueError::new_err(format!(
                "baking object {:?} is not a mesh",
                object_spec.name
            )));
        }
        context
            .getattr("view_layer")?
            .getattr("objects")?
            .setattr("active", &object)?;
        for other in objects.try_iter()? {
            other?.call_method1("select_set", (false,))?;
        }
        object.call_method1("select_set", (true,))?;
        context.getattr("view_layer")?.call_method0("update")?;
        bpy.getattr("ops")?.getattr("object")?.call_method(
            "convert",
            (),
            Some(&kwargs(
                py,
                &[(
                    "target",
                    "MESH"
                        .into_pyobject(py)
                        .expect("string conversion to Python is infallible")
                        .into_any()
                        .unbind(),
                )],
            )?),
        )?;
        let object = objects.get_item(object_spec.name.as_str())?;
        let mesh = object.getattr("data")?;
        if mesh.getattr("polygons")?.len()? == 0 {
            return Err(pyo3::exceptions::PyValueError::new_err(format!(
                "baking object {:?} has empty evaluated geometry",
                object_spec.name
            )));
        }
        let slots = mesh.getattr("materials")?;
        let sources = &source_materials[object_index];
        if slots.len()? == 0 {
            for material in sources {
                if !material.bind(py).is_none() {
                    slots.call_method1("append", (material.bind(py),))?;
                }
            }
        }
        let object_slots = object.getattr("material_slots")?;
        for index in 0..slots.len()? {
            if slots.get_item(index)?.is_none()
                && let Some(material) = sources.get(index)
                && !material.bind(py).is_none()
            {
                object_slots
                    .get_item(index)?
                    .setattr("material", material.bind(py))?;
            }
        }
        if slots.len()? == 0 {
            return Err(pyo3::exceptions::PyValueError::new_err(format!(
                "baking object {:?} has no material",
                object_spec.name
            )));
        }
        bpy.getattr("ops")?.getattr("object")?.call_method(
            "mode_set",
            (),
            Some(&kwargs(
                py,
                &[(
                    "mode",
                    "EDIT"
                        .into_pyobject(py)
                        .expect("string conversion to Python is infallible")
                        .into_any()
                        .unbind(),
                )],
            )?),
        )?;
        bpy.getattr("ops")?.getattr("mesh")?.call_method(
            "select_all",
            (),
            Some(&kwargs(
                py,
                &[(
                    "action",
                    "SELECT"
                        .into_pyobject(py)
                        .expect("string conversion to Python is infallible")
                        .into_any()
                        .unbind(),
                )],
            )?),
        )?;
        let uv_layers = mesh.getattr("uv_layers")?;
        if uv_layers.len()? > 0 {
            uv_layers.call_method1("remove", (uv_layers.get_item(0)?,))?;
        }
        uv_layers.call_method(
            "new",
            (),
            Some(&kwargs(
                py,
                &[(
                    "name",
                    "SimForgeBakeUV"
                        .into_pyobject(py)
                        .expect("string conversion to Python is infallible")
                        .into_any()
                        .unbind(),
                )],
            )?),
        )?;
        let uv_kwargs = kwargs(
            py,
            &[
                (
                    "angle_limit",
                    std::f64::consts::FRAC_PI_4
                        .into_pyobject(py)
                        .expect("f64 conversion to Python is infallible")
                        .into_any()
                        .unbind(),
                ),
                (
                    "island_margin",
                    (f64::from(spec.margin.max(1)) / f64::from(spec.resolution))
                        .into_pyobject(py)
                        .expect("f64 conversion to Python is infallible")
                        .into_any()
                        .unbind(),
                ),
                (
                    "rotate_method",
                    "AXIS_ALIGNED"
                        .into_pyobject(py)
                        .expect("string conversion to Python is infallible")
                        .into_any()
                        .unbind(),
                ),
                (
                    "margin_method",
                    "ADD"
                        .into_pyobject(py)
                        .expect("string conversion to Python is infallible")
                        .into_any()
                        .unbind(),
                ),
                (
                    "scale_to_bounds",
                    true.into_pyobject(py)
                        .expect("bool conversion to Python is infallible")
                        .to_owned()
                        .into_any()
                        .unbind(),
                ),
            ],
        )?;
        bpy.getattr("ops")?
            .getattr("uv")?
            .call_method("smart_project", (), Some(&uv_kwargs))?;
        bpy.getattr("ops")?.getattr("object")?.call_method(
            "mode_set",
            (),
            Some(&kwargs(
                py,
                &[(
                    "mode",
                    "OBJECT"
                        .into_pyobject(py)
                        .expect("string conversion to Python is infallible")
                        .into_any()
                        .unbind(),
                )],
            )?),
        )?;
        let materials = (0..slots.len()?)
            .map(|i| slots.get_item(i).map(Bound::unbind))
            .collect::<PyResult<Vec<_>>>()?;
        let mut plans = Vec::with_capacity(materials.len());
        for (index, material) in materials.iter().enumerate() {
            let material = material.bind(py);
            if material.is_none() {
                return Err(pyo3::exceptions::PyValueError::new_err(format!(
                    "baking object {:?} has empty evaluated material slot {index}",
                    object_spec.name
                )));
            }
            if !material.getattr("use_nodes")?.extract::<bool>()? {
                return Err(pyo3::exceptions::PyValueError::new_err(format!(
                    "evaluated bake material on {:?} must use shader nodes",
                    object_spec.name
                )));
            }
            let principled = resolve_active_principled(material, 0)?;
            validate_principled_links(&principled, &spec.maps)?;
            plans.push(MaterialPlan {
                principled: principled.unbind(),
            });
        }
        prepared.push(PreparedObject { materials, plans });
    }
    Ok(prepared)
}

/// Bake requested material maps and return their delivered image artifacts.
///
/// # Errors
///
/// Returns an error when cancellation is requested, the bake exceeds recipe or
/// artifact limits, Blender rejects an operation, or an output file cannot be
/// created or validated.
///
/// # Panics
///
/// Panics only if a fixed primitive conversion unexpectedly fails despite `PyO3`'s
/// `Infallible` conversion contract.
// This is one ordered Blender operator transaction; splitting it risks changing
// scene state, bake order, or material restoration behavior.
#[allow(clippy::too_many_lines)]
pub fn apply(
    session: &BlenderSession,
    request: &GenerationRequest<'_>,
    spec: &BakeSpec,
) -> Result<BakeOutput> {
    request.cancellation.check()?;
    let mesh_count = request.recipe.objects.len();
    if mesh_count == 0 {
        return Err(invalid("texture baking requires at least one mesh object"));
    }
    if request.formats.is_empty() {
        return Err(invalid(
            "texture baking requires at least one requested export format",
        ));
    }
    // Blender's float image buffer uses four f32 channels. Account for twice that
    // amount per texel to include the active bake buffer and a conservative copy.
    let estimated_bytes = u64::from(spec.resolution)
        .checked_mul(u64::from(spec.resolution))
        .and_then(|n| n.checked_mul(mesh_count as u64))
        .and_then(|n| n.checked_mul(spec.maps.len() as u64))
        .and_then(|n| n.checked_mul(32))
        .ok_or_else(|| invalid("bake image memory estimate overflow"))?;
    if estimated_bytes > request.limits.max_artifact_bytes {
        return Err(invalid(format!(
            "bake images require a conservative {estimated_bytes} byte buffer, exceeding artifact byte limit {}",
            request.limits.max_artifact_bytes
        )));
    }
    request.cancellation.check()?;
    let sources = session
        .with_python(|access| {
            let bpy = access.raw_python().import("bpy")?;
            Ok(source_materials_for_request(&bpy, request)?)
        })
        .map_err(backend)?;
    request.cancellation.check()?;
    let prepared = session
        .with_python(|access| {
            let py = access.raw_python();
            let bpy = py.import("bpy")?;
            Ok(realize_and_preflight(py, &bpy, request, spec, &sources)?)
        })
        .map_err(backend)?;
    let texture_dir = request.output_dir.join("textures");
    if texture_dir.exists() {
        let texture_metadata = fs::symlink_metadata(&texture_dir)?;
        if texture_metadata.file_type().is_symlink()
            || !texture_metadata.is_dir()
            || fs::read_dir(&texture_dir)?.next().is_some()
        {
            return Err(invalid(
                "bake texture output directory already exists and is not empty",
            ));
        }
    } else {
        fs::create_dir(&texture_dir)?;
    }
    let result = session.with_python(|access| {
        let py = access.raw_python();
        let bpy = py.import("bpy")?;
        let mut temporary_nodes = Vec::<(Py<PyAny>, Py<PyAny>)>::new();
        let mut metallic_defaults = Vec::<(Py<PyAny>, f64)>::new();
        let result = (|| -> blr::BlResult<Result<Vec<String>>> {
            let scene = bpy.getattr("context")?.getattr("scene")?;
            let render = scene.getattr("render")?;
            let cycles = scene.getattr("cycles")?;
            render.setattr("engine", "CYCLES")?;
            cycles.setattr("device", "CPU")?;
            cycles.setattr("samples", spec.samples)?;
            let bake_settings = render.getattr("bake")?;
            bake_settings.setattr("margin", spec.margin)?;
            bake_settings.setattr("target", "IMAGE_TEXTURES")?;
            bake_settings.setattr("use_pass_color", true)?;
            bake_settings.setattr("use_pass_direct", false)?;
            bake_settings.setattr("use_pass_indirect", false)?;
            let objects = bpy.getattr("data")?.getattr("objects")?;
            let mut artifact_paths = Vec::<String>::new();
            for (object_index, object_spec) in request.recipe.objects.iter().enumerate() {
                if let Err(error) = request.cancellation.check() {
                    return Ok(Err(error));
                }
                let object = objects.get_item(object_spec.name.as_str())?;
                let context = bpy.getattr("context")?;
                context
                    .getattr("view_layer")?
                    .getattr("objects")?
                    .setattr("active", &object)?;
                for other in objects.try_iter()? {
                    other?.call_method1("select_set", (false,))?;
                }
                object.call_method1("select_set", (true,))?;
                let PreparedObject { materials, plans } = &prepared[object_index];
                let mut base = None;
                let mut roughness = None;
                let mut normal = None;
                for map in &spec.maps {
                    if let Err(error) = request.cancellation.check() {
                        return Ok(Err(error));
                    }
                    let rel = format!("textures/object_{object_index:04}_{}.png", map.slug());
                    let abs = request.output_dir.join(&rel);
                    if abs.exists() {
                        return Err(pyo3::exceptions::PyFileExistsError::new_err(format!(
                            "bake output already exists: {}",
                            abs.display()
                        ))
                        .into());
                    }
                    let is_data = !matches!(map, BakeMap::BaseColor);
                    let image_kwargs = kwargs(
                        py,
                        &[
                            (
                                "alpha",
                                false
                                    .into_pyobject(py)
                                    .expect("bool conversion to Python is infallible")
                                    .to_owned()
                                    .into_any()
                                    .unbind(),
                            ),
                            (
                                "float_buffer",
                                true.into_pyobject(py)
                                    .expect("bool conversion to Python is infallible")
                                    .to_owned()
                                    .into_any()
                                    .unbind(),
                            ),
                            (
                                "is_data",
                                is_data
                                    .into_pyobject(py)
                                    .expect("bool conversion to Python is infallible")
                                    .to_owned()
                                    .into_any()
                                    .unbind(),
                            ),
                        ],
                    )?;
                    let image = bpy.getattr("data")?.getattr("images")?.call_method(
                        "new",
                        (
                            format!("SimForgeBake_{object_index:04}_{}", map.slug()),
                            i64::from(spec.resolution),
                            i64::from(spec.resolution),
                        ),
                        Some(&image_kwargs),
                    )?;
                    image
                        .getattr("colorspace_settings")?
                        .setattr("name", if is_data { "Non-Color" } else { "sRGB" })?;
                    let first_map_node = temporary_nodes.len();
                    for material in materials {
                        let material = material.bind(py);
                        if !material.getattr("use_nodes")?.extract::<bool>()? {
                            material.setattr("use_nodes", true)?;
                        }
                        let tree = material.getattr("node_tree")?;
                        let node = tree
                            .getattr("nodes")?
                            .call_method1("new", ("ShaderNodeTexImage",))?;
                        temporary_nodes
                            .push((tree.getattr("nodes")?.unbind(), node.clone().unbind()));
                        node.setattr("image", &image)?;
                        node.setattr("select", true)?;
                        tree.getattr("nodes")?.setattr("active", &node)?;
                    }
                    match map {
                        BakeMap::BaseColor => {
                            bake_settings.setattr("use_pass_color", true)?;
                            bake_settings.setattr("use_pass_direct", false)?;
                            bake_settings.setattr("use_pass_indirect", false)?;
                            for plan in plans {
                                let socket = plan
                                    .principled
                                    .bind(py)
                                    .getattr("inputs")?
                                    .get_item("Metallic")?;
                                let value = socket.getattr("default_value")?.extract::<f64>()?;
                                metallic_defaults.push((socket.clone().unbind(), value));
                                socket.setattr("default_value", 0.0)?;
                            }
                            let bake_result = bpy.getattr("ops")?.getattr("object")?.call_method(
                                "bake",
                                (),
                                Some(&kwargs(
                                    py,
                                    &[
                                        (
                                            "type",
                                            "DIFFUSE"
                                                .into_pyobject(py)
                                                .expect("string conversion to Python is infallible")
                                                .into_any()
                                                .unbind(),
                                        ),
                                        (
                                            "pass_filter",
                                            py.import("builtins")?
                                                .getattr("set")?
                                                .call1((PyList::new(py, ["COLOR"])?,))?
                                                .unbind(),
                                        ),
                                    ],
                                )?),
                            );
                            for (socket, value) in metallic_defaults.iter().rev() {
                                socket.bind(py).setattr("default_value", value)?;
                            }
                            metallic_defaults.clear();
                            bake_result?;
                            base = Some(image.clone().unbind());
                        }
                        BakeMap::Roughness => {
                            bpy.getattr("ops")?.getattr("object")?.call_method(
                                "bake",
                                (),
                                Some(&kwargs(
                                    py,
                                    &[(
                                        "type",
                                        "ROUGHNESS"
                                            .into_pyobject(py)
                                            .expect("string conversion to Python is infallible")
                                            .into_any()
                                            .unbind(),
                                    )],
                                )?),
                            )?;
                            roughness = Some(image.clone().unbind());
                        }
                        BakeMap::Normal => {
                            bake_settings.setattr("normal_space", "TANGENT")?;
                            bpy.getattr("ops")?.getattr("object")?.call_method(
                                "bake",
                                (),
                                Some(&kwargs(
                                    py,
                                    &[(
                                        "type",
                                        "NORMAL"
                                            .into_pyobject(py)
                                            .expect("string conversion to Python is infallible")
                                            .into_any()
                                            .unbind(),
                                    )],
                                )?),
                            )?;
                            normal = Some(image.clone().unbind());
                        }
                    }
                    for (nodes, node) in temporary_nodes[first_map_node..].iter().rev() {
                        nodes.bind(py).call_method1("remove", (node.bind(py),))?;
                    }
                    temporary_nodes.truncate(first_map_node);
                    image.setattr("file_format", "PNG")?;
                    image.setattr("filepath_raw", abs.to_string_lossy().as_ref())?;
                    image.call_method0("save")?;
                    image.setattr("filepath", abs.to_string_lossy().as_ref())?;
                    image.call_method0("pack")?;
                    image.setattr("filepath", format!("//{rel}"))?;
                    if !abs.is_file() {
                        return Err(pyo3::exceptions::PyIOError::new_err(format!(
                            "bake did not write {}",
                            abs.display()
                        ))
                        .into());
                    }
                    artifact_paths.push(rel);
                }
                if materials.len() != plans.len() {
                    return Err(pyo3::exceptions::PyValueError::new_err(format!(
                        "evaluated material plan count changed for {:?}: {} materials, {} plans",
                        object_spec.name,
                        materials.len(),
                        plans.len()
                    ))
                    .into());
                }
                for (slot_index, (material, plan)) in materials.iter().zip(plans).enumerate() {
                    let delivery = material.bind(py).call_method0("copy")?;
                    object
                        .getattr("material_slots")?
                        .get_item(slot_index)?
                        .setattr("material", &delivery)?;
                    wire_delivery_material(
                        py,
                        &delivery,
                        plan.principled.bind(py),
                        base.as_ref(),
                        roughness.as_ref(),
                        normal.as_ref(),
                    )?;
                }
            }
            Ok(Ok(artifact_paths))
        })();
        let mut cleanup_error = None;
        for (socket, value) in metallic_defaults.iter().rev() {
            if let Err(error) = socket.bind(py).setattr("default_value", value) {
                cleanup_error.get_or_insert(error.into());
            }
        }
        for (nodes, node) in temporary_nodes.iter().rev() {
            if let Err(error) = nodes.bind(py).call_method1("remove", (node.bind(py),)) {
                cleanup_error.get_or_insert(error.into());
            }
        }
        match result {
            Err(error) => Err(error),
            Ok(Err(error)) => Ok(Err(error)),
            Ok(Ok(_)) if cleanup_error.is_some() => Err(cleanup_error.expect("checked above")),
            Ok(Ok(paths)) => Ok(Ok(paths)),
        }
    });
    let paths = result.map_err(backend)??;
    let mut artifacts = Vec::new();
    let mut total_bytes = 0_u64;
    for relative in paths {
        request.cancellation.check()?;
        let path = request.output_dir.join(&relative);
        let size = fs::metadata(&path)?.len();
        if size == 0 {
            return Err(Error::Backend(format!(
                "bake image is empty: {}",
                path.display()
            )));
        }
        total_bytes = total_bytes
            .checked_add(size)
            .ok_or_else(|| invalid("bake artifact size overflow"))?;
        if total_bytes > request.limits.max_artifact_bytes {
            return Err(invalid("bake image files exceed artifact byte limit"));
        }
        artifacts.push(ProducedArtifact::new(
            PathBuf::from(relative),
            request.formats[0],
        ));
    }
    let mut metadata = BTreeMap::new();
    metadata.insert("blender_bake_engine".into(), "cycles_cpu".into());
    metadata.insert("blender_bake_schema_version".into(), "1".into());
    metadata.insert(
        "blender_bake_resolution".into(),
        spec.resolution.to_string(),
    );
    metadata.insert("blender_bake_samples".into(), spec.samples.to_string());
    metadata.insert("blender_bake_margin".into(), spec.margin.to_string());
    metadata.insert(
        "blender_bake_maps".into(),
        spec.maps
            .iter()
            .map(|m| m.slug())
            .collect::<Vec<_>>()
            .join(","),
    );
    Ok(BakeOutput {
        artifacts,
        metadata,
    })
}

fn kwargs<'py>(py: Python<'py>, values: &[(&str, Py<PyAny>)]) -> PyResult<Bound<'py, PyDict>> {
    let dict = PyDict::new(py);
    for (key, value) in values {
        dict.set_item(key, value.bind(py))?;
    }
    Ok(dict)
}

fn invalid(message: impl Into<String>) -> Error {
    Error::InvalidRecipe(message.into())
}
fn backend(error: impl std::fmt::Display) -> Error {
    Error::Backend(error.to_string())
}
