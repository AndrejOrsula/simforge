//! Bounded Cycles CPU texture baking for the `blender:bake` recipe extension.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use blr::BlenderSession;
use blr::pyo3;
use blr::pyo3::prelude::*;
use blr::pyo3::types::{PyDict, PyList};
use serde::{Deserialize, Serialize};
use simforge_core::{AssetRecipe, Error, GenerationRequest, ProducedArtifact, Result};

/// Recipe extension key for the Cycles CPU texture-bake request described by [`BakeSpec`].
pub const BAKE_EXTENSION: &str = "blender:bake";
/// The only `blender:bake` schema version this reader accepts.
pub const BAKE_SCHEMA_VERSION: u32 = 2;
const MAX_RESOLUTION: u32 = 16_384;
const MAX_SAMPLES: u32 = 4096;
/// Principled inputs zeroed while baking base color, so the diffuse color pass is not darkened
/// by metallic, coat, or sheen layers.
const BASE_COLOR_ZEROED_INPUTS: [&str; 3] = ["Metallic", "Coat Weight", "Sheen Weight"];
/// Smart UV Project angle limit of the legacy baker, in radians (its literal, just under π/4).
// Keep the legacy literal rather than `FRAC_PI_4`, so the fallback unwrap matches legacy exactly.
#[allow(clippy::approx_constant)]
const LEGACY_UV_ANGLE_LIMIT: f64 = 0.785_398;
/// Spacing between packed UV islands, the legacy baker's `pack_islands` margin.
const PACK_ISLAND_MARGIN: f64 = 0.01;

/// A material channel that can be baked to a PNG texture.
///
/// The serialized values are `base_color`, `roughness`, `normal`, `metallic`, and `emission`.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BakeMap {
    /// Base color, baked from the diffuse color pass with metallic, coat, and sheen weights
    /// temporarily zeroed, and saved as sRGB.
    BaseColor,
    /// Roughness, saved as Non-Color data.
    Roughness,
    /// Tangent-space normal, saved as Non-Color data.
    Normal,
    /// Metallic, baked by temporarily routing each Principled BSDF's metallic value through an
    /// emission shader, and saved as Non-Color data.
    Metallic,
    /// Emission color times strength from the emission pass, saved as sRGB.
    Emission,
}

impl BakeMap {
    fn slug(self) -> &'static str {
        match self {
            Self::BaseColor => "base_color",
            Self::Roughness => "roughness",
            Self::Normal => "normal",
            Self::Metallic => "metallic",
            Self::Emission => "emission",
        }
    }

    /// Principled BSDF inputs whose linked sources this map replaces.
    fn replaces(self) -> &'static [&'static str] {
        match self {
            Self::BaseColor => &["Base Color"],
            Self::Roughness => &["Roughness"],
            Self::Normal => &["Normal"],
            Self::Metallic => &["Metallic"],
            Self::Emission => &["Emission Color", "Emission Strength"],
        }
    }

    fn is_color(self) -> bool {
        matches!(self, Self::BaseColor | Self::Emission)
    }
}

/// How a bake treats linked Principled inputs that no requested map replaces.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UnbakedLinks {
    /// Fail before baking. This is the default.
    #[default]
    Reject,
    /// Deliver the input's unlinked default value instead, losing the linked variation. The
    /// legacy Python package baked this way.
    UseDefault,
}

impl UnbakedLinks {
    fn slug(self) -> &'static str {
        match self {
            Self::Reject => "reject",
            Self::UseDefault => "use_default",
        }
    }
}

/// One requested bake map with its own texture size, samples, and margin.
///
/// Resolution is square and ranges from 16 through 16384 pixels per side; samples range from 1
/// through 4096. `margin` is the bake margin in pixels, defaults to `max(1, resolution / 128)`,
/// and must be less than half the resolution.
#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BakeMapSpec {
    /// Material channel to bake.
    pub map: BakeMap,
    /// Width and height of the square output texture, in pixels (16–16384).
    pub resolution: u32,
    /// Cycles CPU bake samples (1–4096).
    pub samples: u32,
    /// Optional bake margin in pixels; defaults to `max(1, resolution / 128)`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub margin: Option<u32>,
}

impl BakeMapSpec {
    /// Create a map request with the default margin, without validating its values.
    #[must_use]
    pub fn new(map: BakeMap, resolution: u32, samples: u32) -> Self {
        Self {
            map,
            resolution,
            samples,
            margin: None,
        }
    }

    /// The effective bake margin in pixels.
    #[must_use]
    pub fn effective_margin(&self) -> u32 {
        self.margin
            .unwrap_or_else(|| (self.resolution / 128).max(1))
    }
}

/// Schema-2 request for the `blender:bake` recipe extension.
///
/// The extension value must be an object containing exactly these fields. `maps` is nonempty,
/// contains each channel at most once, and is baked in the listed order for every recipe object.
/// Unknown fields and schema versions other than 2, including 1, are rejected. Version 2 added
/// per-map resolution, samples and margin, the `metallic` and `emission` maps, materials whose
/// surface mixes several Principled BSDFs through Mix Shader or Add Shader nodes, and
/// `unbaked_links`.
#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BakeSpec {
    /// Extension schema version; currently must be `2`.
    pub schema_version: u32,
    /// Nonempty, duplicate-free ordered list of channels to bake for each object.
    pub maps: Vec<BakeMapSpec>,
    /// Treatment of linked Principled inputs that no requested map replaces; defaults to
    /// [`UnbakedLinks::Reject`].
    #[serde(default)]
    pub unbaked_links: UnbakedLinks,
}

impl BakeSpec {
    /// Create a schema-2 bake request that rejects unbaked links, without validating it.
    ///
    /// Use [`parse_bake`] to validate a request stored in a recipe extension.
    #[must_use]
    pub fn new(maps: Vec<BakeMapSpec>) -> Self {
        Self {
            schema_version: BAKE_SCHEMA_VERSION,
            maps,
            unbaked_links: UnbakedLinks::Reject,
        }
    }

    /// Smart UV Project island margin of the legacy baker: an eighth of a texel of the smallest
    /// requested map. The packing step sets the final spacing.
    fn smart_project_margin(&self) -> f64 {
        let lowest = self
            .maps
            .iter()
            .map(|entry| entry.resolution)
            .min()
            .unwrap_or(MAX_RESOLUTION);
        0.125 / f64::from(lowest)
    }
}

/// Image artifacts and manifest metadata produced by a bake request.
///
/// Textures are written beneath `textures/` as
/// `object_<zero-padded object index>_<map slug>.png`, in recipe-object and
/// requested-map order. Metadata records `blender_bake_engine=cycles_cpu`,
/// `blender_bake_schema_version=2`, `blender_bake_unbaked_links` (`reject` or
/// `use_default`), and `blender_bake_maps` as comma-separated
/// `<slug>:<resolution>:<samples>:<margin>` entries in requested order.
#[non_exhaustive]
#[derive(Clone, Debug, Default)]
pub struct BakeOutput {
    /// Produced texture artifacts; each output object/channel pair contributes
    /// one PNG artifact.
    pub artifacts: Vec<ProducedArtifact>,
    /// String-valued `blender_bake_*` metadata entries described above.
    pub metadata: BTreeMap<String, String>,
}

/// A Principled BSDF reached from a material's active surface, with the node tree that owns it.
struct PrincipledRef {
    pointer: usize,
    node: Py<PyAny>,
    tree: Py<PyAny>,
}

struct MaterialPlan {
    principled: Vec<PrincipledRef>,
}

struct PreparedObject {
    materials: Vec<Py<PyAny>>,
    plans: Vec<MaterialPlan>,
}

/// A temporary Blender change, undone after each map and on every error exit.
enum Mutation {
    /// Restore a socket's scalar default value.
    Default { socket: Py<PyAny>, value: f64 },
    /// Re-create a removed link.
    Link {
        links: Py<PyAny>,
        from: Py<PyAny>,
        to: Py<PyAny>,
    },
    /// Remove an added node.
    Node { nodes: Py<PyAny>, node: Py<PyAny> },
}

/// Undo journaled mutations: added nodes first, then removed links, then defaults, each in
/// reverse order. Every entry is attempted; the first error is returned.
fn restore(py: Python<'_>, journal: &mut Vec<Mutation>) -> PyResult<()> {
    let mut first_error = None;
    let mut record = |result: PyResult<()>| {
        if let Err(error) = result {
            first_error.get_or_insert(error);
        }
    };
    for mutation in journal.iter().rev() {
        if let Mutation::Node { nodes, node } = mutation {
            record(
                nodes
                    .bind(py)
                    .call_method1("remove", (node.bind(py),))
                    .map(drop),
            );
        }
    }
    for mutation in journal.iter().rev() {
        if let Mutation::Link { links, from, to } = mutation {
            record(
                links
                    .bind(py)
                    .call_method1("new", (from.bind(py), to.bind(py)))
                    .map(drop),
            );
        }
    }
    for mutation in journal.iter().rev() {
        if let Mutation::Default { socket, value } = mutation {
            record(socket.bind(py).setattr("default_value", *value));
        }
    }
    journal.clear();
    first_error.map_or(Ok(()), Err)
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
    if spec.schema_version != BAKE_SCHEMA_VERSION {
        return Err(invalid(format!(
            "unsupported {BAKE_EXTENSION} schema version {} (expected {BAKE_SCHEMA_VERSION})",
            spec.schema_version
        )));
    }
    if spec.maps.is_empty() {
        return Err(invalid("bake maps must not be empty"));
    }
    let mut unique = BTreeSet::new();
    for entry in &spec.maps {
        if !unique.insert(entry.map) {
            return Err(invalid("bake maps must be unique"));
        }
        if !(16..=MAX_RESOLUTION).contains(&entry.resolution) {
            return Err(invalid(format!(
                "bake resolution must be in 16..={MAX_RESOLUTION}"
            )));
        }
        if !(1..=MAX_SAMPLES).contains(&entry.samples) {
            return Err(invalid(format!(
                "bake samples must be in 1..={MAX_SAMPLES}"
            )));
        }
        if u64::from(entry.effective_margin()) * 2 >= u64::from(entry.resolution) {
            return Err(invalid("bake margin must be less than half the resolution"));
        }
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

/// Collect every Principled BSDF that feeds the material's active surface output, following
/// shader groups, Mix Shader and Add Shader inputs, and reroutes. Each node appears once.
fn surface_principled(material: &Bound<'_, PyAny>) -> PyResult<Vec<PrincipledRef>> {
    let tree = material.getattr("node_tree")?;
    let output = active_material_output(&tree.getattr("nodes")?)?;
    let surface = output.getattr("inputs")?.get_item("Surface")?;
    let links = surface.getattr("links")?;
    if links.len()? != 1 {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "active Material Output Surface must have exactly one shader link",
        ));
    }
    let link = links.get_item(0)?;
    let mut found = Vec::new();
    visit_shader(
        &link.getattr("from_node")?,
        &link.getattr("from_socket")?,
        &tree,
        0,
        &mut found,
        &mut BTreeMap::new(),
    )?;
    if found.is_empty() {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "bake surface reaches no Principled BSDF",
        ));
    }
    Ok(found)
}

/// Node outputs already walked, keyed by node pointer and output socket identifier, with the
/// deepest depth each was walked from. A walk from that depth or shallower reaches the same
/// Principled nodes and no new depth or structural error, so it is skipped; a deeper one is
/// walked again so the depth limit still applies to every path.
type WalkedShaders = BTreeMap<(usize, String), usize>;

/// Check the depth limit and record the walk; `false` when an equal or deeper walk of this node
/// output already happened.
fn enter_shader(
    node: &Bound<'_, PyAny>,
    output_socket: &Bound<'_, PyAny>,
    depth: usize,
    walked: &mut WalkedShaders,
) -> PyResult<bool> {
    if depth > 64 {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "bake shader graph nesting exceeds 64 levels",
        ));
    }
    let pointer: usize = node.call_method0("as_pointer")?.extract()?;
    let output_id: String = output_socket.getattr("identifier")?.extract()?;
    match walked.entry((pointer, output_id)) {
        Entry::Occupied(entry) if *entry.get() >= depth => Ok(false),
        Entry::Occupied(mut entry) => {
            entry.insert(depth);
            Ok(true)
        }
        Entry::Vacant(entry) => {
            entry.insert(depth);
            Ok(true)
        }
    }
}

fn visit_shader(
    node: &Bound<'_, PyAny>,
    output_socket: &Bound<'_, PyAny>,
    tree: &Bound<'_, PyAny>,
    depth: usize,
    found: &mut Vec<PrincipledRef>,
    walked: &mut WalkedShaders,
) -> PyResult<()> {
    if !enter_shader(node, output_socket, depth, walked)? {
        return Ok(());
    }
    let follow = |socket: Bound<'_, PyAny>,
                  found: &mut Vec<PrincipledRef>,
                  walked: &mut WalkedShaders|
     -> PyResult<()> {
        let links = socket.getattr("links")?;
        if links.len()? == 0 {
            return Ok(());
        }
        let link = links.get_item(0)?;
        visit_shader(
            &link.getattr("from_node")?,
            &link.getattr("from_socket")?,
            tree,
            depth + 1,
            found,
            walked,
        )
    };
    match node.getattr("type")?.extract::<String>()?.as_str() {
        "BSDF_PRINCIPLED" => {
            let pointer: usize = node.call_method0("as_pointer")?.extract()?;
            if !found.iter().any(|entry| entry.pointer == pointer) {
                found.push(PrincipledRef {
                    pointer,
                    node: node.clone().unbind(),
                    tree: tree.clone().unbind(),
                });
            }
            Ok(())
        }
        "MIX_SHADER" => {
            let inputs = node.getattr("inputs")?;
            follow(inputs.get_item(1)?, found, walked)?;
            follow(inputs.get_item(2)?, found, walked)
        }
        "ADD_SHADER" => {
            let inputs = node.getattr("inputs")?;
            follow(inputs.get_item(0)?, found, walked)?;
            follow(inputs.get_item(1)?, found, walked)
        }
        "REROUTE" => follow(node.getattr("inputs")?.get_item(0)?, found, walked),
        "GROUP" => {
            let group_tree = node.getattr("node_tree")?;
            let mut outputs = Vec::new();
            for candidate in group_tree.getattr("nodes")?.try_iter()? {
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
            visit_shader(
                &link.getattr("from_node")?,
                &link.getattr("from_socket")?,
                &group_tree,
                depth + 1,
                found,
                walked,
            )
        }
        kind => Err(pyo3::exceptions::PyValueError::new_err(format!(
            "unsupported active bake surface node {kind:?}; only Principled BSDF, Mix Shader, Add Shader, reroute and shader-group nodes are supported",
        ))),
    }
}

fn validate_principled_links(principled: &Bound<'_, PyAny>, spec: &BakeSpec) -> PyResult<()> {
    if spec.unbaked_links == UnbakedLinks::UseDefault {
        return Ok(());
    }
    for socket in principled.getattr("inputs")?.try_iter()? {
        let socket = socket?;
        if !socket.getattr("is_linked")?.extract::<bool>()? {
            continue;
        }
        let name: String = socket.getattr("name")?.extract()?;
        let baked = spec
            .maps
            .iter()
            .any(|entry| entry.map.replaces().contains(&name.as_str()));
        if !baked {
            return Err(pyo3::exceptions::PyValueError::new_err(format!(
                "linked Principled input {name:?} is not replaced by a requested bake map; request that map or set unbaked_links to use_default",
            )));
        }
    }
    Ok(())
}

/// Scalar or vector default value of an unlinked socket, for agreement checks.
fn socket_default(socket: &Bound<'_, PyAny>) -> Option<Vec<f64>> {
    let value = socket.getattr("default_value").ok()?;
    if let Ok(scalar) = value.extract::<f64>() {
        return Some(vec![scalar]);
    }
    value.extract::<Vec<f64>>().ok()
}

/// Copy each delivery input's unlinked default when every source Principled BSDF agrees on it.
fn copy_agreed_defaults(
    py: Python<'_>,
    delivery_inputs: &Bound<'_, PyAny>,
    sources: &[PrincipledRef],
) -> PyResult<()> {
    for input in delivery_inputs.try_iter()? {
        let input = input?;
        let name: String = input.getattr("name")?.extract()?;
        let mut agreed: Option<Bound<'_, PyAny>> = None;
        let mut agreed_value: Option<Vec<f64>> = None;
        let mut consistent = true;
        for source in sources {
            let Ok(socket) = source
                .node
                .bind(py)
                .getattr("inputs")?
                .get_item(name.as_str())
            else {
                consistent = false;
                break;
            };
            let value = socket_default(&socket);
            if value.is_none() {
                consistent = false;
                break;
            }
            match &agreed_value {
                None => {
                    agreed_value.clone_from(&value);
                    agreed = Some(socket.getattr("default_value")?);
                }
                Some(previous) if Some(previous) == value.as_ref() => {}
                Some(_) => {
                    consistent = false;
                    break;
                }
            }
        }
        if consistent && let Some(value) = agreed {
            input.setattr("default_value", value)?;
        }
    }
    Ok(())
}

fn wire_delivery_material(
    py: Python<'_>,
    material: &Bound<'_, PyAny>,
    sources: &[PrincipledRef],
    baked: &BTreeMap<BakeMap, Py<PyAny>>,
) -> PyResult<()> {
    let tree = material.getattr("node_tree")?;
    let nodes = tree.getattr("nodes")?;
    let links = tree.getattr("links")?;
    let output = active_material_output(&nodes)?;
    let surface = output.getattr("inputs")?.get_item("Surface")?;
    let delivery_shader = nodes.call_method1("new", ("ShaderNodeBsdfPrincipled",))?;
    let mut delivered = vec![output.clone(), delivery_shader.clone()];
    let delivery_inputs = delivery_shader.getattr("inputs")?;
    copy_agreed_defaults(py, &delivery_inputs, sources)?;
    for (map, image) in baked {
        let colorspace = if map.is_color() { "sRGB" } else { "Non-Color" };
        let texture = delivery_texture(py, &nodes, image, colorspace)?;
        let color = texture.getattr("outputs")?.get_item("Color")?;
        delivered.push(texture.clone());
        match map {
            BakeMap::Normal => {
                let normal_map = nodes.call_method1("new", ("ShaderNodeNormalMap",))?;
                delivered.push(normal_map.clone());
                links.call_method1(
                    "new",
                    (&color, normal_map.getattr("inputs")?.get_item("Color")?),
                )?;
                links.call_method1(
                    "new",
                    (
                        normal_map.getattr("outputs")?.get_item("Normal")?,
                        delivery_inputs.get_item("Normal")?,
                    ),
                )?;
            }
            BakeMap::Emission => {
                links.call_method1("new", (&color, delivery_inputs.get_item("Emission Color")?))?;
                delivery_inputs
                    .get_item("Emission Strength")?
                    .setattr("default_value", 1.0)?;
            }
            BakeMap::BaseColor | BakeMap::Roughness | BakeMap::Metallic => {
                let input = match map {
                    BakeMap::BaseColor => "Base Color",
                    BakeMap::Roughness => "Roughness",
                    _ => "Metallic",
                };
                links.call_method1("new", (&color, delivery_inputs.get_item(input)?))?;
            }
        }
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
    // The delivery copy carries only the baked graph. Dropping the source nodes keeps
    // exporters that pick the first Principled BSDF (USD preview surface) on the baked one and
    // stops the copy from referencing source node groups.
    let delivered = delivered
        .iter()
        .map(|node| node.call_method0("as_pointer")?.extract::<usize>())
        .collect::<PyResult<BTreeSet<_>>>()?;
    let existing = nodes.try_iter()?.collect::<PyResult<Vec<_>>>()?;
    for node in existing {
        if !delivered.contains(&node.call_method0("as_pointer")?.extract::<usize>()?) {
            nodes.call_method1("remove", (node,))?;
        }
    }
    // With the source shader gone, the delivery shader takes Blender's default node name.
    delivery_shader.setattr("name", "Principled BSDF")?;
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

/// Material slot indices referenced by any face, clamped to the last slot as Blender renders them.
fn used_material_indices(
    py: Python<'_>,
    mesh: &Bound<'_, PyAny>,
    slot_count: usize,
) -> PyResult<BTreeSet<usize>> {
    let polygons = mesh.getattr("polygons")?;
    let buffer = py
        .import("array")?
        .getattr("array")?
        .call1(("i", vec![0_i32]))?
        .call_method1("__mul__", (polygons.len()?,))?;
    polygons.call_method1("foreach_get", ("material_index", &buffer))?;
    let last = slot_count.saturating_sub(1);
    py.import("builtins")?
        .getattr("set")?
        .call1((&buffer,))?
        .try_iter()?
        .map(|index| {
            Ok(usize::try_from(index?.extract::<i64>()?)
                .unwrap_or(0)
                .min(last))
        })
        .collect()
}

/// Create the material used for empty evaluated slots: Blender's default Principled surface.
fn new_default_surface<'py>(bpy: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let material = bpy
        .getattr("data")?
        .getattr("materials")?
        .call_method1("new", ("SimForgeDefaultSurface",))?;
    if !material.getattr("use_nodes")?.extract::<bool>()? {
        material.setattr("use_nodes", true)?;
    }
    Ok(material)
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
            "bake requires exactly one active Material Output, found {}",
            outputs.len()
        )));
    }
    Ok(outputs.remove(0))
}

/// Unique Principled nodes across all of an object's slot materials.
fn unique_principled(plans: &[MaterialPlan]) -> Vec<&PrincipledRef> {
    let mut seen = BTreeSet::new();
    plans
        .iter()
        .flat_map(|plan| &plan.principled)
        .filter(|entry| seen.insert(entry.pointer))
        .collect()
}

/// Zero metallic, coat and sheen weights (unlinking linked sources) for the base-color pass.
fn prepare_base_color(
    py: Python<'_>,
    principled: &[&PrincipledRef],
    journal: &mut Vec<Mutation>,
) -> PyResult<()> {
    for entry in principled {
        let inputs = entry.node.bind(py).getattr("inputs")?;
        let tree_links = entry.tree.bind(py).getattr("links")?;
        for name in BASE_COLOR_ZEROED_INPUTS {
            let Ok(socket) = inputs.get_item(name) else {
                continue;
            };
            let existing = socket
                .getattr("links")?
                .try_iter()?
                .collect::<PyResult<Vec<_>>>()?;
            for link in existing {
                journal.push(Mutation::Link {
                    links: tree_links.clone().unbind(),
                    from: link.getattr("from_socket")?.unbind(),
                    to: socket.clone().unbind(),
                });
                tree_links.call_method1("remove", (link,))?;
            }
            let value = socket.getattr("default_value")?.extract::<f64>()?;
            journal.push(Mutation::Default {
                socket: socket.clone().unbind(),
                value,
            });
            socket.setattr("default_value", 0.0)?;
        }
    }
    Ok(())
}

/// Route each Principled BSDF's metallic value through an emission shader in its place.
///
/// The metallic source drives the float Strength socket under a white Color, so Blender converts a
/// linked color or vector exactly as the Metallic socket does and the baked map stays grayscale.
fn prepare_metallic(
    py: Python<'_>,
    principled: &[&PrincipledRef],
    journal: &mut Vec<Mutation>,
) -> PyResult<()> {
    for entry in principled {
        let node = entry.node.bind(py);
        let tree = entry.tree.bind(py);
        let nodes = tree.getattr("nodes")?;
        let tree_links = tree.getattr("links")?;
        let emission = nodes.call_method1("new", ("ShaderNodeEmission",))?;
        journal.push(Mutation::Node {
            nodes: nodes.clone().unbind(),
            node: emission.clone().unbind(),
        });
        let emission_inputs = emission.getattr("inputs")?;
        emission_inputs
            .get_item("Color")?
            .setattr("default_value", (1.0, 1.0, 1.0, 1.0))?;
        let strength = emission_inputs.get_item("Strength")?;
        let metallic = node.getattr("inputs")?.get_item("Metallic")?;
        let metallic_links = metallic.getattr("links")?;
        if metallic_links.len()? > 0 {
            tree_links.call_method1(
                "new",
                (
                    metallic_links.get_item(0)?.getattr("from_socket")?,
                    &strength,
                ),
            )?;
        } else {
            let value = metallic.getattr("default_value")?.extract::<f64>()?;
            strength.setattr("default_value", value)?;
        }
        let bsdf = node.getattr("outputs")?.get_item("BSDF")?;
        let emission_out = emission.getattr("outputs")?.get_item("Emission")?;
        let outgoing = bsdf
            .getattr("links")?
            .try_iter()?
            .collect::<PyResult<Vec<_>>>()?;
        for link in outgoing {
            let to = link.getattr("to_socket")?;
            journal.push(Mutation::Link {
                links: tree_links.clone().unbind(),
                from: bsdf.clone().unbind(),
                to: to.clone().unbind(),
            });
            tree_links.call_method1("remove", (link,))?;
            tree_links.call_method1("new", (&emission_out, to))?;
        }
    }
    Ok(())
}

fn bake_pass(py: Python<'_>, bpy: &Bound<'_, PyAny>, pass: &str, color_only: bool) -> PyResult<()> {
    let arguments = PyDict::new(py);
    arguments.set_item("type", pass)?;
    if color_only {
        arguments.set_item(
            "pass_filter",
            py.import("builtins")?
                .getattr("set")?
                .call1((PyList::new(py, ["COLOR"])?,))?,
        )?;
    }
    bpy.getattr("ops")?
        .getattr("object")?
        .call_method("bake", (), Some(&arguments))?;
    Ok(())
}

/// Unwrap the active object's mesh into a fresh `SimForgeBakeUV` layer as the legacy baker did:
/// a minimum-stretch unwrap of every face, then Smart UV Project instead when Blender reports
/// an island it failed to solve, then packing the islands to fill the unit square. Returns with
/// the object in edit mode.
fn unwrap_for_bake(
    py: Python<'_>,
    bpy: &Bound<'_, PyAny>,
    mesh: &Bound<'_, PyAny>,
    spec: &BakeSpec,
) -> PyResult<()> {
    let text = |value: &str| -> Py<PyAny> {
        value
            .into_pyobject(py)
            .expect("string conversion to Python is infallible")
            .into_any()
            .unbind()
    };
    let float = |value: f64| -> Py<PyAny> {
        value
            .into_pyobject(py)
            .expect("f64 conversion to Python is infallible")
            .into_any()
            .unbind()
    };
    // Replace the layer in object mode: in edit mode `uv_layers.new` returns no layer.
    let uv_layers = mesh.getattr("uv_layers")?;
    if uv_layers.len()? > 0 {
        uv_layers.call_method1("remove", (uv_layers.get_item(0)?,))?;
    }
    let layer = uv_layers.call_method(
        "new",
        (),
        Some(&kwargs(py, &[("name", text("SimForgeBakeUV"))])?),
    )?;
    // The operators unwrap the active layer and the bake samples the render layer; a mesh that
    // kept a second source layer would otherwise leave either pointing at that layer.
    layer.setattr("active", true)?;
    layer.setattr("active_render", true)?;
    bpy.getattr("ops")?.getattr("object")?.call_method(
        "mode_set",
        (),
        Some(&kwargs(py, &[("mode", text("EDIT"))])?),
    )?;
    bpy.getattr("ops")?.getattr("mesh")?.call_method(
        "select_all",
        (),
        Some(&kwargs(py, &[("action", text("SELECT"))])?),
    )?;
    let uv = bpy.getattr("ops")?.getattr("uv")?;
    // Blender writes operator warnings to Python's stdout; the legacy baker captured them the
    // same way to detect "Unwrap failed to solve N of M island(s)".
    let reports = py.import("io")?.call_method0("StringIO")?;
    let redirect = py
        .import("contextlib")?
        .call_method1("redirect_stdout", (&reports,))?;
    redirect.call_method0("__enter__")?;
    let unwrapped = uv.call_method(
        "unwrap",
        (),
        Some(&kwargs(py, &[("method", text("MINIMUM_STRETCH"))])?),
    );
    redirect.call_method1("__exit__", (py.None(), py.None(), py.None()))?;
    unwrapped?;
    if reports
        .call_method0("getvalue")?
        .extract::<String>()?
        .contains("failed")
    {
        uv.call_method(
            "smart_project",
            (),
            Some(&kwargs(
                py,
                &[
                    ("angle_limit", float(LEGACY_UV_ANGLE_LIMIT)),
                    ("island_margin", float(spec.smart_project_margin())),
                    ("rotate_method", text("AXIS_ALIGNED")),
                    ("margin_method", text("ADD")),
                    (
                        "scale_to_bounds",
                        true.into_pyobject(py)
                            .expect("bool conversion to Python is infallible")
                            .to_owned()
                            .into_any()
                            .unbind(),
                    ),
                ],
            )?),
        )?;
    }
    uv.call_method(
        "pack_islands",
        (),
        Some(&kwargs(py, &[("margin", float(PACK_ISLAND_MARGIN))])?),
    )?;
    Ok(())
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
    let mut default_surface: Option<Bound<'_, PyAny>> = None;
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
        // Geometry Nodes can leave a slot empty, for example when generated geometry carries
        // materials but the object had none. Drop empty slots that no face uses, as the legacy
        // baker did; Blender shifts higher face indices down with each removed slot.
        let used = used_material_indices(py, &mesh, slots.len()?)?;
        for index in (0..slots.len()?).rev() {
            if slots.get_item(index)?.is_none() && !used.contains(&index) {
                slots.call_method(
                    "pop",
                    (),
                    Some(&kwargs(
                        py,
                        &[(
                            "index",
                            index
                                .into_pyobject(py)
                                .expect("integer conversion to Python is infallible")
                                .into_any()
                                .unbind(),
                        )],
                    )?),
                )?;
            }
        }
        // Blender renders faces in a remaining empty slot with its default surface, so bake them
        // from an explicit default Principled material.
        for index in 0..slots.len()? {
            if slots.get_item(index)?.is_none() {
                let default = match &default_surface {
                    Some(material) => material,
                    None => default_surface.insert(new_default_surface(bpy)?),
                };
                object_slots.get_item(index)?.setattr("material", default)?;
            }
        }
        if slots.len()? == 0 {
            return Err(pyo3::exceptions::PyValueError::new_err(format!(
                "baking object {:?} has no material",
                object_spec.name
            )));
        }
        unwrap_for_bake(py, bpy, &mesh, spec)?;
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
            let principled = surface_principled(material)?;
            for entry in &principled {
                validate_principled_links(entry.node.bind(py), spec)?;
            }
            plans.push(MaterialPlan { principled });
        }
        prepared.push(PreparedObject { materials, plans });
    }
    Ok(prepared)
}

/// Estimated float-buffer bytes for baking `spec` on `mesh_count` objects.
fn bake_buffer_estimate(spec: &BakeSpec, mesh_count: usize) -> Result<u64> {
    // Every baked image is counted at four f32 channels per texel, the size of the Cycles
    // result it is baked from, although the retained image holds 8-bit channels, and one more
    // such buffer is counted for the largest map while it bakes. The bound is conservative.
    let texels =
        |entry: &BakeMapSpec| u64::from(entry.resolution).checked_mul(u64::from(entry.resolution));
    let largest = spec
        .maps
        .iter()
        .map(texels)
        .try_fold(0_u64, |largest, n| n.map(|n| largest.max(n)));
    spec.maps
        .iter()
        .try_fold(0_u64, |total, entry| {
            texels(entry)
                .and_then(|n| n.checked_mul(mesh_count as u64))
                .and_then(|n| total.checked_add(n))
        })
        .and_then(|retained| largest.and_then(|largest| retained.checked_add(largest)))
        .and_then(|n| n.checked_mul(16))
        .ok_or_else(|| invalid("bake image memory estimate overflow"))
}

/// Bake requested material maps and return their delivered image artifacts.
///
/// Temporary bake changes are restored on every exit. Preparation (realized modifiers,
/// generated UVs, default surfaces) and delivery (baked images, delivered materials and their
/// renamed sources) change the scene for good, also when a later step fails, so a caller
/// discards the scene after an error, as the generator does.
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
    let estimated_bytes = bake_buffer_estimate(spec, mesh_count)?;
    if estimated_bytes > request.limits.max_artifact_bytes {
        return Err(invalid(format!(
            "bake images need an estimated {estimated_bytes} bytes of float buffers, exceeding artifact byte limit {}",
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
        let mut journal = Vec::<Mutation>::new();
        let result = bake_objects(py, &bpy, request, spec, &prepared, &mut journal);
        let cleanup = restore(py, &mut journal);
        match (result, cleanup) {
            (Err(error), _) => Err(error),
            (Ok(Err(error)), _) => Ok(Err(error)),
            (Ok(Ok(_)), Err(error)) => Err(error.into()),
            (Ok(Ok(paths)), Ok(())) => Ok(Ok(paths)),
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
    let metadata = bake_metadata(spec);
    Ok(BakeOutput {
        artifacts,
        metadata,
    })
}

fn bake_metadata(spec: &BakeSpec) -> BTreeMap<String, String> {
    let mut metadata = BTreeMap::new();
    metadata.insert("blender_bake_engine".into(), "cycles_cpu".into());
    metadata.insert(
        "blender_bake_schema_version".into(),
        BAKE_SCHEMA_VERSION.to_string(),
    );
    metadata.insert(
        "blender_bake_unbaked_links".into(),
        spec.unbaked_links.slug().into(),
    );
    metadata.insert(
        "blender_bake_maps".into(),
        spec.maps
            .iter()
            .map(|entry| {
                format!(
                    "{}:{}:{}:{}",
                    entry.map.slug(),
                    entry.resolution,
                    entry.samples,
                    entry.effective_margin()
                )
            })
            .collect::<Vec<_>>()
            .join(","),
    );
    metadata
}

fn new_bake_image<'py>(
    py: Python<'py>,
    bpy: &Bound<'py, PyAny>,
    object_index: usize,
    entry: &BakeMapSpec,
) -> PyResult<Bound<'py, PyAny>> {
    let map = entry.map;
    let image_kwargs = PyDict::new(py);
    image_kwargs.set_item("alpha", false)?;
    // 8-bit channels, like legacy SimForge: PNG output is 8-bit RGB.
    image_kwargs.set_item("float_buffer", false)?;
    image_kwargs.set_item("is_data", !map.is_color())?;
    let image = bpy.getattr("data")?.getattr("images")?.call_method(
        "new",
        (
            format!("SimForgeBake_{object_index:04}_{}", map.slug()),
            i64::from(entry.resolution),
            i64::from(entry.resolution),
        ),
        Some(&image_kwargs),
    )?;
    image
        .getattr("colorspace_settings")?
        .setattr("name", if map.is_color() { "sRGB" } else { "Non-Color" })?;
    Ok(image)
}

fn save_bake_image(image: &Bound<'_, PyAny>, abs: &std::path::Path, rel: &str) -> PyResult<()> {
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
        )));
    }
    Ok(())
}

/// Bake every requested map for every object and rewire delivery materials. Temporary changes
/// go to `journal`; the caller restores it on every exit.
fn bake_objects(
    py: Python<'_>,
    bpy: &Bound<'_, PyAny>,
    request: &GenerationRequest<'_>,
    spec: &BakeSpec,
    prepared: &[PreparedObject],
    journal: &mut Vec<Mutation>,
) -> blr::BlResult<Result<Vec<String>>> {
    let scene = bpy.getattr("context")?.getattr("scene")?;
    let render = scene.getattr("render")?;
    let cycles = scene.getattr("cycles")?;
    render.setattr("engine", "CYCLES")?;
    cycles.setattr("device", "CPU")?;
    let bake_settings = render.getattr("bake")?;
    bake_settings.setattr("target", "IMAGE_TEXTURES")?;
    bake_settings.setattr("use_pass_color", true)?;
    bake_settings.setattr("use_pass_direct", false)?;
    bake_settings.setattr("use_pass_indirect", false)?;
    bake_settings.setattr("normal_space", "TANGENT")?;
    let objects = bpy.getattr("data")?.getattr("objects")?;
    let mut artifact_paths = Vec::<String>::new();
    let mut source_names = BTreeMap::<usize, String>::new();
    for (object_index, object_spec) in request.recipe.objects.iter().enumerate() {
        if let Err(error) = request.cancellation.check() {
            return Ok(Err(error));
        }
        let object = objects.get_item(object_spec.name.as_str())?;
        bpy.getattr("context")?
            .getattr("view_layer")?
            .getattr("objects")?
            .setattr("active", &object)?;
        for other in objects.try_iter()? {
            other?.call_method1("select_set", (false,))?;
        }
        object.call_method1("select_set", (true,))?;
        let PreparedObject { materials, plans } = &prepared[object_index];
        let principled = unique_principled(plans);
        let mut baked = BTreeMap::new();
        for entry in &spec.maps {
            if let Err(error) = request.cancellation.check() {
                return Ok(Err(error));
            }
            let map = entry.map;
            let rel = format!("textures/object_{object_index:04}_{}.png", map.slug());
            let abs = request.output_dir.join(&rel);
            if abs.exists() {
                return Err(pyo3::exceptions::PyFileExistsError::new_err(format!(
                    "bake output already exists: {}",
                    abs.display()
                ))
                .into());
            }
            cycles.setattr("samples", entry.samples)?;
            bake_settings.setattr("margin", entry.effective_margin())?;
            let image = new_bake_image(py, bpy, object_index, entry)?;
            for material in materials {
                let material = material.bind(py);
                if !material.getattr("use_nodes")?.extract::<bool>()? {
                    material.setattr("use_nodes", true)?;
                }
                let nodes = material.getattr("node_tree")?.getattr("nodes")?;
                let node = nodes.call_method1("new", ("ShaderNodeTexImage",))?;
                journal.push(Mutation::Node {
                    nodes: nodes.clone().unbind(),
                    node: node.clone().unbind(),
                });
                node.setattr("image", &image)?;
                node.setattr("select", true)?;
                nodes.setattr("active", &node)?;
            }
            match map {
                BakeMap::BaseColor => {
                    prepare_base_color(py, &principled, journal)?;
                    bake_pass(py, bpy, "DIFFUSE", true)?;
                }
                BakeMap::Roughness => bake_pass(py, bpy, "ROUGHNESS", false)?,
                BakeMap::Normal => bake_pass(py, bpy, "NORMAL", false)?,
                BakeMap::Metallic => {
                    prepare_metallic(py, &principled, journal)?;
                    bake_pass(py, bpy, "EMIT", false)?;
                }
                BakeMap::Emission => bake_pass(py, bpy, "EMIT", false)?,
            }
            restore(py, journal)?;
            save_bake_image(&image, &abs, &rel)?;
            artifact_paths.push(rel);
            baked.insert(map, image.unbind());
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
        deliver_materials(
            py,
            &object,
            &prepared[object_index],
            &baked,
            &mut source_names,
        )?;
    }
    Ok(Ok(artifact_paths))
}

/// Replaces each evaluated slot's material with a delivered copy wired to the baked images.
/// Slots that share a source material share one copy: the object's baked images are the same
/// for each of them.
fn deliver_materials(
    py: Python<'_>,
    object: &Bound<'_, PyAny>,
    prepared: &PreparedObject,
    baked: &BTreeMap<BakeMap, Py<PyAny>>,
    source_names: &mut BTreeMap<usize, String>,
) -> PyResult<()> {
    let mut deliveries = BTreeMap::<usize, Bound<'_, PyAny>>::new();
    for (slot_index, (material, plan)) in prepared.materials.iter().zip(&prepared.plans).enumerate()
    {
        let source = material.bind(py);
        let pointer: usize = source.call_method0("as_pointer")?.extract()?;
        let delivery = match deliveries.entry(pointer) {
            Entry::Occupied(entry) => entry.get().clone(),
            Entry::Vacant(entry) => {
                let delivery = source.call_method0("copy")?;
                take_source_name(source, pointer, &delivery, source_names)?;
                wire_delivery_material(py, &delivery, &plan.principled, baked)?;
                entry.insert(delivery).clone()
            }
        };
        object
            .getattr("material_slots")?
            .get_item(slot_index)?
            .setattr("material", &delivery)?;
    }
    Ok(())
}

/// Gives a delivered copy its source material's name, so baked exports name materials as
/// unbaked ones do. The source is renamed out of the way once; when several objects bake the
/// same source, the first object's copy takes its name and Blender suffixes the later ones.
fn take_source_name(
    source: &Bound<'_, PyAny>,
    pointer: usize,
    delivery: &Bound<'_, PyAny>,
    source_names: &mut BTreeMap<usize, String>,
) -> PyResult<()> {
    if let Entry::Vacant(entry) = source_names.entry(pointer) {
        let name: String = source.getattr("name")?.extract()?;
        source.setattr("name", format!("{name}.simforge-bake-source"))?;
        entry.insert(name);
    }
    delivery.setattr("name", &source_names[&pointer])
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
