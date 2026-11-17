//! Bounded Cycles CPU texture baking for the `blender:bake` recipe extension.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::{fmt, fs};

use blr::BlenderSession;
use blr::pyo3::exceptions::{PyFileExistsError, PyIOError, PyValueError};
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
        validate_bake_map_spec(entry, &mut unique)?;
    }
    Ok(Some(spec))
}

/// Validate uniqueness, resolution, samples, and margin for one requested bake map.
fn validate_bake_map_spec(entry: &BakeMapSpec, unique: &mut BTreeSet<BakeMap>) -> Result<()> {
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
    Ok(())
}

fn source_materials_for_request(
    bpy: &Bound<'_, PyAny>,
    request: &GenerationRequest<'_>,
) -> PyResult<Vec<Vec<Py<PyAny>>>> {
    let objects = bpy.getattr("data")?.getattr("objects")?;
    let mut all = Vec::with_capacity(request.recipe.objects.len());
    for object_spec in &request.recipe.objects {
        all.push(object_material_slots(&objects, &object_spec.name)?);
    }
    Ok(all)
}

/// Extract the un-evaluated material slot references for a named mesh object.
fn object_material_slots(objects: &Bound<'_, PyAny>, name: &str) -> PyResult<Vec<Py<PyAny>>> {
    let object = objects.get_item(name)?;
    if object.getattr("type")?.extract::<String>()? != "MESH" {
        return Err(PyValueError::new_err(format!(
            "baking object {name:?} is not a mesh"
        )));
    }
    let slots = object.getattr("data")?.getattr("materials")?;
    (0..slots.len()?)
        .map(|index| slots.get_item(index).map(Bound::unbind))
        .collect()
}

/// Collect every Principled BSDF that feeds the material's active surface output, following
/// shader groups, Mix Shader and Add Shader inputs, and reroutes. Each node appears once.
fn surface_principled(material: &Bound<'_, PyAny>) -> PyResult<Vec<PrincipledRef>> {
    let tree = material.getattr("node_tree")?;
    let link = active_surface_link(&tree)?;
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
        return Err(PyValueError::new_err(
            "bake surface reaches no Principled BSDF",
        ));
    }
    Ok(found)
}

/// Return the single link connected to `tree`'s active Material Output `Surface` socket.
fn active_surface_link<'py>(tree: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let output = active_material_output(&tree.getattr("nodes")?)?;
    let surface = output.getattr("inputs")?.get_item("Surface")?;
    let links = surface.getattr("links")?;
    if links.len()? != 1 {
        return Err(PyValueError::new_err(
            "active Material Output Surface must have exactly one shader link",
        ));
    }
    links.get_item(0)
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
        return Err(PyValueError::new_err(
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
    match node.getattr("type")?.extract::<String>()?.as_str() {
        "BSDF_PRINCIPLED" => record_principled(node, tree, found),
        "MIX_SHADER" => follow_shader_inputs(node, tree, &[1, 2], depth, found, walked),
        "ADD_SHADER" => follow_shader_inputs(node, tree, &[0, 1], depth, found, walked),
        "REROUTE" => follow_shader_inputs(node, tree, &[0], depth, found, walked),
        "GROUP" => visit_shader_group(node, output_socket, depth, found, walked),
        kind => Err(PyValueError::new_err(format!(
            "unsupported active bake surface node {kind:?}; only Principled BSDF, Mix Shader, Add Shader, reroute and shader-group nodes are supported",
        ))),
    }
}

/// Record a `BSDF_PRINCIPLED` node once in `found`.
fn record_principled(
    node: &Bound<'_, PyAny>,
    tree: &Bound<'_, PyAny>,
    found: &mut Vec<PrincipledRef>,
) -> PyResult<()> {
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

/// Visit shader nodes linked to the indexed input sockets on `node`.
fn follow_shader_inputs(
    node: &Bound<'_, PyAny>,
    tree: &Bound<'_, PyAny>,
    indices: &[usize],
    depth: usize,
    found: &mut Vec<PrincipledRef>,
    walked: &mut WalkedShaders,
) -> PyResult<()> {
    let inputs = node.getattr("inputs")?;
    for &index in indices {
        follow_shader_socket(&inputs.get_item(index)?, tree, depth, found, walked)?;
    }
    Ok(())
}

/// Visit the shader node linked into `socket`, if any.
fn follow_shader_socket(
    socket: &Bound<'_, PyAny>,
    tree: &Bound<'_, PyAny>,
    depth: usize,
    found: &mut Vec<PrincipledRef>,
    walked: &mut WalkedShaders,
) -> PyResult<()> {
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
}

/// Traverse into the active group output socket of a shader `GROUP` node.
fn visit_shader_group(
    node: &Bound<'_, PyAny>,
    output_socket: &Bound<'_, PyAny>,
    depth: usize,
    found: &mut Vec<PrincipledRef>,
    walked: &mut WalkedShaders,
) -> PyResult<()> {
    let group_tree = node.getattr("node_tree")?;
    let group_output = active_group_output(&group_tree)?;
    let matching_input = matching_group_input(&group_output, output_socket)?;
    let links = matching_input.getattr("links")?;
    if links.len()? != 1 {
        return Err(PyValueError::new_err(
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

/// Return the single active group output node inside `group_tree`.
fn active_group_output<'py>(group_tree: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let mut outputs = active_nodes_of_type(&group_tree.getattr("nodes")?, "GROUP_OUTPUT")?;
    if outputs.len() != 1 {
        return Err(PyValueError::new_err(format!(
            "active shader group must have one active Group Output, found {}",
            outputs.len()
        )));
    }
    Ok(outputs.remove(0))
}

/// Return the single input socket on `group_output` corresponding to `output_socket`.
fn matching_group_input<'py>(
    group_output: &Bound<'py, PyAny>,
    output_socket: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let output_id: String = output_socket.getattr("identifier")?.extract()?;
    let output_name: String = output_socket.getattr("name")?.extract()?;
    let mut matching_inputs =
        collect_matching_group_inputs(group_output, &output_id, &output_name)?;
    if matching_inputs.len() != 1 {
        return Err(PyValueError::new_err(format!(
            "shader group output socket {output_name:?} is ambiguous or missing",
        )));
    }
    Ok(matching_inputs.remove(0))
}

/// Collect input sockets on `group_output` matching `output_id` or `output_name`.
fn collect_matching_group_inputs<'py>(
    group_output: &Bound<'py, PyAny>,
    output_id: &str,
    output_name: &str,
) -> PyResult<Vec<Bound<'py, PyAny>>> {
    let mut matching_inputs = Vec::new();
    for input in group_output.getattr("inputs")?.try_iter()? {
        let input = input?;
        if socket_matches_id_or_name(&input, output_id, output_name)? {
            matching_inputs.push(input);
        }
    }
    Ok(matching_inputs)
}

/// Return whether `input`'s `identifier` or `name` matches `output_id` or `output_name`.
fn socket_matches_id_or_name(
    input: &Bound<'_, PyAny>,
    output_id: &str,
    output_name: &str,
) -> PyResult<bool> {
    let identifier: String = input.getattr("identifier")?.extract()?;
    let name: String = input.getattr("name")?.extract()?;
    Ok(identifier == output_id || name == output_name)
}

fn validate_principled_links(principled: &Bound<'_, PyAny>, spec: &BakeSpec) -> PyResult<()> {
    if spec.unbaked_links == UnbakedLinks::UseDefault {
        return Ok(());
    }
    for socket in principled.getattr("inputs")?.try_iter()? {
        validate_principled_socket_link(&socket?, spec)?;
    }
    Ok(())
}

/// Ensure a linked Principled input socket is replaced by one of the requested bake maps.
fn validate_principled_socket_link(socket: &Bound<'_, PyAny>, spec: &BakeSpec) -> PyResult<()> {
    if !socket.getattr("is_linked")?.extract::<bool>()? {
        return Ok(());
    }
    let name: String = socket.getattr("name")?.extract()?;
    let baked = spec
        .maps
        .iter()
        .any(|entry| entry.map.replaces().contains(&name.as_str()));
    if !baked {
        return Err(PyValueError::new_err(format!(
            "linked Principled input {name:?} is not replaced by a requested bake map; request that map or set unbaked_links to use_default",
        )));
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
        if let Some(value) = agreed_socket_default(py, &name, sources)? {
            input.setattr("default_value", value)?;
        }
    }
    Ok(())
}

/// Return the shared default value for socket `name` if all `sources` expose and agree on it.
fn agreed_socket_default<'py>(
    py: Python<'py>,
    name: &str,
    sources: &[PrincipledRef],
) -> PyResult<Option<Bound<'py, PyAny>>> {
    let mut agreed: Option<(Vec<f64>, Bound<'py, PyAny>)> = None;
    for source in sources {
        let Some((values, socket)) = source_socket_default(py, source, name)? else {
            return Ok(None);
        };
        match &agreed {
            None => agreed = Some((values, socket.getattr("default_value")?)),
            Some((previous, _)) if *previous == values => {}
            Some(_) => return Ok(None),
        }
    }
    Ok(agreed.map(|(_, value)| value))
}

/// Read the scalar or vector default value and socket from `source` for input `name`.
fn source_socket_default<'py>(
    py: Python<'py>,
    source: &PrincipledRef,
    name: &str,
) -> PyResult<Option<(Vec<f64>, Bound<'py, PyAny>)>> {
    let Ok(socket) = source.node.bind(py).getattr("inputs")?.get_item(name) else {
        return Ok(None);
    };
    let Some(values) = socket_default(&socket) else {
        return Ok(None);
    };
    Ok(Some((values, socket)))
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
    let (output, surface) = active_surface_socket(&nodes)?;
    let (delivery_shader, delivery_inputs) = create_delivery_shader(py, &nodes, sources)?;
    let mut delivered = vec![output, delivery_shader.clone()];
    wire_baked_maps(py, &nodes, &links, &delivery_inputs, baked, &mut delivered)?;
    replace_surface_links(&links, &surface, &delivery_shader)?;
    prune_non_delivery_nodes(&nodes, &delivered)?;
    // With the source shader gone, the delivery shader takes Blender's default node name.
    delivery_shader.setattr("name", "Principled BSDF")?;
    Ok(())
}

/// Return the active Material Output node and its `Surface` input socket.
fn active_surface_socket<'py>(
    nodes: &Bound<'py, PyAny>,
) -> PyResult<(Bound<'py, PyAny>, Bound<'py, PyAny>)> {
    let output = active_material_output(nodes)?;
    let surface = output.getattr("inputs")?.get_item("Surface")?;
    Ok((output, surface))
}

/// Add the delivered `ShaderNodeBsdfPrincipled` node and copy agreed unlinked defaults onto it.
fn create_delivery_shader<'py>(
    py: Python<'py>,
    nodes: &Bound<'py, PyAny>,
    sources: &[PrincipledRef],
) -> PyResult<(Bound<'py, PyAny>, Bound<'py, PyAny>)> {
    let delivery_shader = nodes.call_method1("new", ("ShaderNodeBsdfPrincipled",))?;
    let delivery_inputs = delivery_shader.getattr("inputs")?;
    copy_agreed_defaults(py, &delivery_inputs, sources)?;
    Ok((delivery_shader, delivery_inputs))
}

/// Wire every baked image texture in `baked` into `delivery_inputs`.
fn wire_baked_maps<'py>(
    py: Python<'py>,
    nodes: &Bound<'py, PyAny>,
    links: &Bound<'py, PyAny>,
    delivery_inputs: &Bound<'py, PyAny>,
    baked: &BTreeMap<BakeMap, Py<PyAny>>,
    delivered: &mut Vec<Bound<'py, PyAny>>,
) -> PyResult<()> {
    for (&map, image) in baked {
        wire_baked_map_node(py, nodes, links, delivery_inputs, map, image, delivered)?;
    }
    Ok(())
}

/// Create and wire one baked texture node onto `delivery_inputs`, recording added nodes.
fn wire_baked_map_node<'py>(
    py: Python<'py>,
    nodes: &Bound<'py, PyAny>,
    links: &Bound<'py, PyAny>,
    delivery_inputs: &Bound<'py, PyAny>,
    map: BakeMap,
    image: &Py<PyAny>,
    delivered: &mut Vec<Bound<'py, PyAny>>,
) -> PyResult<()> {
    let colorspace = if map.is_color() { "sRGB" } else { "Non-Color" };
    let texture = delivery_texture(py, nodes, image, colorspace)?;
    let color = texture.getattr("outputs")?.get_item("Color")?;
    delivered.push(texture);
    match map {
        BakeMap::Normal => wire_normal_map(nodes, links, &color, delivery_inputs, delivered),
        BakeMap::Emission => wire_emission_map(links, &color, delivery_inputs),
        BakeMap::BaseColor | BakeMap::Roughness | BakeMap::Metallic => {
            wire_scalar_map(links, &color, delivery_inputs, scalar_delivery_input(map))
        }
    }
}

/// Wire a baked tangent-space normal texture through a `ShaderNodeNormalMap` node.
fn wire_normal_map<'py>(
    nodes: &Bound<'py, PyAny>,
    links: &Bound<'py, PyAny>,
    color: &Bound<'py, PyAny>,
    delivery_inputs: &Bound<'py, PyAny>,
    delivered: &mut Vec<Bound<'py, PyAny>>,
) -> PyResult<()> {
    let normal_map = nodes.call_method1("new", ("ShaderNodeNormalMap",))?;
    delivered.push(normal_map.clone());
    links.call_method1(
        "new",
        (color, normal_map.getattr("inputs")?.get_item("Color")?),
    )?;
    links.call_method1(
        "new",
        (
            normal_map.getattr("outputs")?.get_item("Normal")?,
            delivery_inputs.get_item("Normal")?,
        ),
    )?;
    Ok(())
}

/// Wire a baked emission texture into `Emission Color` and set `Emission Strength` to `1.0`.
fn wire_emission_map(
    links: &Bound<'_, PyAny>,
    color: &Bound<'_, PyAny>,
    delivery_inputs: &Bound<'_, PyAny>,
) -> PyResult<()> {
    links.call_method1("new", (color, delivery_inputs.get_item("Emission Color")?))?;
    delivery_inputs
        .get_item("Emission Strength")?
        .setattr("default_value", 1.0)
}

/// Link a baked color output directly to a single Principled input socket.
fn wire_scalar_map(
    links: &Bound<'_, PyAny>,
    color: &Bound<'_, PyAny>,
    delivery_inputs: &Bound<'_, PyAny>,
    input_name: &str,
) -> PyResult<()> {
    links.call_method1("new", (color, delivery_inputs.get_item(input_name)?))?;
    Ok(())
}

/// Return the Principled input socket name for a directly wired scalar or base-color map.
fn scalar_delivery_input(map: BakeMap) -> &'static str {
    match map {
        BakeMap::BaseColor => "Base Color",
        BakeMap::Roughness => "Roughness",
        _ => "Metallic",
    }
}

/// Replace any links feeding `surface` with a link from `delivery_shader`'s `BSDF` output.
fn replace_surface_links(
    links: &Bound<'_, PyAny>,
    surface: &Bound<'_, PyAny>,
    delivery_shader: &Bound<'_, PyAny>,
) -> PyResult<()> {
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

/// Remove every node in `nodes` that is not in `delivered`, dropping source shader graphs.
fn prune_non_delivery_nodes(
    nodes: &Bound<'_, PyAny>,
    delivered: &[Bound<'_, PyAny>],
) -> PyResult<()> {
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
    let buffer = polygon_material_buffer(py, mesh)?;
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

/// Fill a Python `array('i')` with each polygon's `material_index`.
fn polygon_material_buffer<'py>(
    py: Python<'py>,
    mesh: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let polygons = mesh.getattr("polygons")?;
    let buffer = py
        .import("array")?
        .getattr("array")?
        .call1(("i", vec![0_i32]))?
        .call_method1("__mul__", (polygons.len()?,))?;
    polygons.call_method1("foreach_get", ("material_index", &buffer))?;
    Ok(buffer)
}

/// Create the material used for empty evaluated slots: Blender's default Principled surface.
fn new_default_surface<'py>(bpy: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let material = bpy
        .getattr("data")?
        .getattr("materials")?
        .call_method1("new", ("SimForgeDefaultSurface",))?;
    ensure_material_uses_nodes(&material)?;
    Ok(material)
}

fn active_material_output<'py>(nodes: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let mut outputs = active_nodes_of_type(nodes, "OUTPUT_MATERIAL")?;
    if outputs.len() != 1 {
        return Err(PyValueError::new_err(format!(
            "bake requires exactly one active Material Output, found {}",
            outputs.len()
        )));
    }
    Ok(outputs.remove(0))
}

/// Collect every node in `nodes` with `type == kind` and `is_active_output == true`.
fn active_nodes_of_type<'py>(
    nodes: &Bound<'py, PyAny>,
    kind: &str,
) -> PyResult<Vec<Bound<'py, PyAny>>> {
    let mut outputs = Vec::new();
    for node in nodes.try_iter()? {
        let node = node?;
        if is_active_output_of_type(&node, kind)? {
            outputs.push(node);
        }
    }
    Ok(outputs)
}

/// Return whether `node` has `type == kind` and `is_active_output == true`.
fn is_active_output_of_type(node: &Bound<'_, PyAny>, kind: &str) -> PyResult<bool> {
    Ok(node.getattr("type")?.extract::<String>()? == kind
        && node.getattr("is_active_output")?.extract::<bool>()?)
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
            zero_principled_input(&tree_links, &socket, journal)?;
        }
    }
    Ok(())
}

/// Unlink and zero a Principled input socket, journaling removed links and its prior default.
fn zero_principled_input(
    tree_links: &Bound<'_, PyAny>,
    socket: &Bound<'_, PyAny>,
    journal: &mut Vec<Mutation>,
) -> PyResult<()> {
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
    socket.setattr("default_value", 0.0)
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
        prepare_metallic_entry(py, entry, journal)?;
    }
    Ok(())
}

/// Route one Principled BSDF's metallic value through a temporary white emission node.
fn prepare_metallic_entry(
    py: Python<'_>,
    entry: &PrincipledRef,
    journal: &mut Vec<Mutation>,
) -> PyResult<()> {
    let node = entry.node.bind(py);
    let tree = entry.tree.bind(py);
    let nodes = tree.getattr("nodes")?;
    let tree_links = tree.getattr("links")?;
    let emission = create_metallic_emission(&nodes, journal)?;
    connect_metallic_strength(node, &emission, &tree_links)?;
    rewire_bsdf_to_emission(node, &emission, &tree_links, journal)
}

/// Add a journaled `ShaderNodeEmission` with white `Color` for metallic baking.
fn create_metallic_emission<'py>(
    nodes: &Bound<'py, PyAny>,
    journal: &mut Vec<Mutation>,
) -> PyResult<Bound<'py, PyAny>> {
    let emission = nodes.call_method1("new", ("ShaderNodeEmission",))?;
    journal.push(Mutation::Node {
        nodes: nodes.clone().unbind(),
        node: emission.clone().unbind(),
    });
    emission
        .getattr("inputs")?
        .get_item("Color")?
        .setattr("default_value", (1.0, 1.0, 1.0, 1.0))?;
    Ok(emission)
}

/// Drive `emission`'s `Strength` socket from `node`'s `Metallic` link or default value.
fn connect_metallic_strength(
    node: &Bound<'_, PyAny>,
    emission: &Bound<'_, PyAny>,
    tree_links: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let strength = emission.getattr("inputs")?.get_item("Strength")?;
    let metallic = node.getattr("inputs")?.get_item("Metallic")?;
    if let Some(source_socket) = first_linked_source_socket(&metallic)? {
        tree_links.call_method1("new", (source_socket, &strength))?;
    } else {
        let value = metallic.getattr("default_value")?.extract::<f64>()?;
        strength.setattr("default_value", value)?;
    }
    Ok(())
}

/// Return the upstream `from_socket` of `socket`'s first link, if linked.
fn first_linked_source_socket<'py>(
    socket: &Bound<'py, PyAny>,
) -> PyResult<Option<Bound<'py, PyAny>>> {
    let links = socket.getattr("links")?;
    if links.len()? == 0 {
        return Ok(None);
    }
    Ok(Some(links.get_item(0)?.getattr("from_socket")?))
}

/// Rewire every outgoing `BSDF` link on `node` to `emission`'s `Emission` output.
fn rewire_bsdf_to_emission(
    node: &Bound<'_, PyAny>,
    emission: &Bound<'_, PyAny>,
    tree_links: &Bound<'_, PyAny>,
    journal: &mut Vec<Mutation>,
) -> PyResult<()> {
    let bsdf = node.getattr("outputs")?.get_item("BSDF")?;
    let emission_out = emission.getattr("outputs")?.get_item("Emission")?;
    let outgoing = bsdf
        .getattr("links")?
        .try_iter()?
        .collect::<PyResult<Vec<_>>>()?;
    for link in outgoing {
        rewire_single_bsdf_link(&bsdf, &emission_out, tree_links, link, journal)?;
    }
    Ok(())
}

/// Journal and replace one outgoing `BSDF` link with a link from `emission_out`.
fn rewire_single_bsdf_link(
    bsdf: &Bound<'_, PyAny>,
    emission_out: &Bound<'_, PyAny>,
    tree_links: &Bound<'_, PyAny>,
    link: Bound<'_, PyAny>,
    journal: &mut Vec<Mutation>,
) -> PyResult<()> {
    let to = link.getattr("to_socket")?;
    journal.push(Mutation::Link {
        links: tree_links.clone().unbind(),
        from: bsdf.clone().unbind(),
        to: to.clone().unbind(),
    });
    tree_links.call_method1("remove", (link,))?;
    tree_links.call_method1("new", (emission_out, to))?;
    Ok(())
}

fn bake_pass(py: Python<'_>, bpy: &Bound<'_, PyAny>, pass: &str, color_only: bool) -> PyResult<()> {
    let arguments = PyDict::new(py);
    arguments.set_item("type", pass)?;
    if color_only {
        arguments.set_item("pass_filter", color_pass_filter(py)?)?;
    }
    bpy.getattr("ops")?
        .getattr("object")?
        .call_method("bake", (), Some(&arguments))?;
    Ok(())
}

/// Build the `{"COLOR"}` pass-filter set for Cycles diffuse color baking.
fn color_pass_filter(py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
    py.import("builtins")?
        .getattr("set")?
        .call1((PyList::new(py, ["COLOR"])?,))
}

/// Convert a Rust `&str` to a Python string object.
fn py_str(py: Python<'_>, value: &str) -> Py<PyAny> {
    value
        .into_pyobject(py)
        .expect("string conversion to Python is infallible")
        .into_any()
        .unbind()
}

/// Convert a Rust `f64` to a Python float object.
fn py_f64(py: Python<'_>, value: f64) -> Py<PyAny> {
    value
        .into_pyobject(py)
        .expect("f64 conversion to Python is infallible")
        .into_any()
        .unbind()
}

/// Convert a Rust `bool` to a Python bool object.
fn py_bool(py: Python<'_>, value: bool) -> Py<PyAny> {
    value
        .into_pyobject(py)
        .expect("bool conversion to Python is infallible")
        .to_owned()
        .into_any()
        .unbind()
}

/// Convert a Rust `usize` to a Python integer object.
fn py_usize(py: Python<'_>, value: usize) -> Py<PyAny> {
    value
        .into_pyobject(py)
        .expect("integer conversion to Python is infallible")
        .into_any()
        .unbind()
}

/// Ensure `material.use_nodes` is enabled.
fn ensure_material_uses_nodes(material: &Bound<'_, PyAny>) -> PyResult<()> {
    if !material.getattr("use_nodes")?.extract::<bool>()? {
        material.setattr("use_nodes", true)?;
    }
    Ok(())
}

/// Switch Blender's active object mode (e.g. `"OBJECT"` or `"EDIT"`).
fn set_object_mode(py: Python<'_>, bpy: &Bound<'_, PyAny>, mode: &str) -> PyResult<()> {
    bpy.getattr("ops")?.getattr("object")?.call_method(
        "mode_set",
        (),
        Some(&kwargs(py, &[("mode", py_str(py, mode))])?),
    )?;
    Ok(())
}

/// Make `object` the sole selected and active object in `context.view_layer`.
fn select_only_active_object(
    context: &Bound<'_, PyAny>,
    objects: &Bound<'_, PyAny>,
    object: &Bound<'_, PyAny>,
) -> PyResult<()> {
    context
        .getattr("view_layer")?
        .getattr("objects")?
        .setattr("active", object)?;
    for other in objects.try_iter()? {
        other?.call_method1("select_set", (false,))?;
    }
    object.call_method1("select_set", (true,))?;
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
    reset_bake_uv_layer(py, mesh)?;
    enter_edit_mode_select_all(py, bpy)?;
    let uv = bpy.getattr("ops")?.getattr("uv")?;
    if minimum_stretch_unwrap_failed(py, &uv)? {
        smart_project_uv(py, &uv, spec)?;
    }
    uv.call_method(
        "pack_islands",
        (),
        Some(&kwargs(py, &[("margin", py_f64(py, PACK_ISLAND_MARGIN))])?),
    )?;
    Ok(())
}

/// Replace any existing primary UV layer with an active, render-active `SimForgeBakeUV` layer.
fn reset_bake_uv_layer(py: Python<'_>, mesh: &Bound<'_, PyAny>) -> PyResult<()> {
    // Replace the layer in object mode: in edit mode `uv_layers.new` returns no layer.
    let uv_layers = mesh.getattr("uv_layers")?;
    if uv_layers.len()? > 0 {
        uv_layers.call_method1("remove", (uv_layers.get_item(0)?,))?;
    }
    let layer = uv_layers.call_method(
        "new",
        (),
        Some(&kwargs(py, &[("name", py_str(py, "SimForgeBakeUV"))])?),
    )?;
    // The operators unwrap the active layer and the bake samples the render layer; a mesh that
    // kept a second source layer would otherwise leave either pointing at that layer.
    layer.setattr("active", true)?;
    layer.setattr("active_render", true)?;
    Ok(())
}

/// Switch to edit mode and select all mesh geometry prior to UV unwrapping.
fn enter_edit_mode_select_all(py: Python<'_>, bpy: &Bound<'_, PyAny>) -> PyResult<()> {
    set_object_mode(py, bpy, "EDIT")?;
    bpy.getattr("ops")?.getattr("mesh")?.call_method(
        "select_all",
        (),
        Some(&kwargs(py, &[("action", py_str(py, "SELECT"))])?),
    )?;
    Ok(())
}

/// Run minimum-stretch unwrap while capturing stdout, returning whether Blender reported failure.
fn minimum_stretch_unwrap_failed(py: Python<'_>, uv: &Bound<'_, PyAny>) -> PyResult<bool> {
    let reports = capture_minimum_stretch_unwrap(py, uv)?;
    Ok(reports.contains("failed"))
}

/// Run `bpy.ops.uv.unwrap(method="MINIMUM_STRETCH")` with stdout captured and return the output.
fn capture_minimum_stretch_unwrap(py: Python<'_>, uv: &Bound<'_, PyAny>) -> PyResult<String> {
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
        Some(&kwargs(py, &[("method", py_str(py, "MINIMUM_STRETCH"))])?),
    );
    redirect.call_method1("__exit__", (py.None(), py.None(), py.None()))?;
    unwrapped?;
    reports.call_method0("getvalue")?.extract::<String>()
}

/// Run Smart UV Project fallback with the legacy baker's settings.
fn smart_project_uv(py: Python<'_>, uv: &Bound<'_, PyAny>, spec: &BakeSpec) -> PyResult<()> {
    uv.call_method(
        "smart_project",
        (),
        Some(&kwargs(
            py,
            &[
                ("angle_limit", py_f64(py, LEGACY_UV_ANGLE_LIMIT)),
                ("island_margin", py_f64(py, spec.smart_project_margin())),
                ("rotate_method", py_str(py, "AXIS_ALIGNED")),
                ("margin_method", py_str(py, "ADD")),
                ("scale_to_bounds", py_bool(py, true)),
            ],
        )?),
    )?;
    Ok(())
}

/// Cached scene handles shared across objects during `realize_and_preflight`.
struct PreflightTargets<'a, 'py> {
    context: &'a Bound<'py, PyAny>,
    objects: &'a Bound<'py, PyAny>,
}

// Keep Blender selection, realization, UV creation, and material checks in one
// ordered pass because each step operates on the same active scene state.
fn realize_and_preflight(
    py: Python<'_>,
    bpy: &Bound<'_, PyAny>,
    request: &GenerationRequest<'_>,
    spec: &BakeSpec,
    source_materials: &[Vec<Py<PyAny>>],
) -> PyResult<Vec<PreparedObject>> {
    let context = bpy.getattr("context")?;
    let objects = bpy.getattr("data")?.getattr("objects")?;
    let targets = PreflightTargets {
        context: &context,
        objects: &objects,
    };
    let mut prepared = Vec::with_capacity(request.recipe.objects.len());
    let mut default_surface: Option<Bound<'_, PyAny>> = None;
    for (object_index, object_spec) in request.recipe.objects.iter().enumerate() {
        prepared.push(prepare_single_object(
            py,
            bpy,
            &targets,
            &object_spec.name,
            spec,
            &source_materials[object_index],
            &mut default_surface,
        )?);
    }
    Ok(prepared)
}

/// Realize modifiers, normalize material slots, unwrap UVs, and plan shaders for one object.
fn prepare_single_object<'py>(
    py: Python<'py>,
    bpy: &Bound<'py, PyAny>,
    targets: &PreflightTargets<'_, 'py>,
    object_name: &str,
    spec: &BakeSpec,
    sources: &[Py<PyAny>],
    default_surface: &mut Option<Bound<'py, PyAny>>,
) -> PyResult<PreparedObject> {
    activate_mesh_for_realize(targets.context, targets.objects, object_name)?;
    let (object, mesh) = convert_active_to_mesh(py, bpy, targets.objects, object_name)?;
    let slots = reconcile_material_slots(
        py,
        bpy,
        &object,
        &mesh,
        sources,
        object_name,
        default_surface,
    )?;
    unwrap_for_bake(py, bpy, &mesh, spec)?;
    set_object_mode(py, bpy, "OBJECT")?;
    build_prepared_object(py, &slots, object_name, spec)
}

/// Verify `object_name` is a mesh, select it exclusively, and update the view layer.
fn activate_mesh_for_realize(
    context: &Bound<'_, PyAny>,
    objects: &Bound<'_, PyAny>,
    object_name: &str,
) -> PyResult<()> {
    let object = objects.get_item(object_name)?;
    if object.getattr("type")?.extract::<String>()? != "MESH" {
        return Err(PyValueError::new_err(format!(
            "baking object {object_name:?} is not a mesh"
        )));
    }
    select_only_active_object(context, objects, &object)?;
    context.getattr("view_layer")?.call_method0("update")?;
    Ok(())
}

/// Realize evaluated geometry via `convert(target="MESH")` and return the object and its mesh.
fn convert_active_to_mesh<'py>(
    py: Python<'py>,
    bpy: &Bound<'py, PyAny>,
    objects: &Bound<'py, PyAny>,
    object_name: &str,
) -> PyResult<(Bound<'py, PyAny>, Bound<'py, PyAny>)> {
    bpy.getattr("ops")?.getattr("object")?.call_method(
        "convert",
        (),
        Some(&kwargs(py, &[("target", py_str(py, "MESH"))])?),
    )?;
    let object = objects.get_item(object_name)?;
    let mesh = object.getattr("data")?;
    if mesh.getattr("polygons")?.len()? == 0 {
        return Err(PyValueError::new_err(format!(
            "baking object {object_name:?} has empty evaluated geometry"
        )));
    }
    Ok((object, mesh))
}

/// Restore source materials, prune unused empty slots, and fill remaining empty slots.
fn reconcile_material_slots<'py>(
    py: Python<'py>,
    bpy: &Bound<'py, PyAny>,
    object: &Bound<'py, PyAny>,
    mesh: &Bound<'py, PyAny>,
    sources: &[Py<PyAny>],
    object_name: &str,
    default_surface: &mut Option<Bound<'py, PyAny>>,
) -> PyResult<Bound<'py, PyAny>> {
    let slots = mesh.getattr("materials")?;
    let object_slots = object.getattr("material_slots")?;
    append_missing_slot_materials(py, &slots, sources)?;
    fill_empty_slots_from_sources(py, &slots, &object_slots, sources)?;
    drop_unused_empty_slots(py, mesh, &slots)?;
    fill_empty_slots_with_default(bpy, &slots, &object_slots, default_surface)?;
    if slots.len()? == 0 {
        return Err(PyValueError::new_err(format!(
            "baking object {object_name:?} has no material"
        )));
    }
    Ok(slots)
}

/// Append non-empty `sources` onto `slots` when evaluated geometry produced zero slots.
fn append_missing_slot_materials(
    py: Python<'_>,
    slots: &Bound<'_, PyAny>,
    sources: &[Py<PyAny>],
) -> PyResult<()> {
    if slots.len()? != 0 {
        return Ok(());
    }
    for material in sources {
        if !material.bind(py).is_none() {
            slots.call_method1("append", (material.bind(py),))?;
        }
    }
    Ok(())
}

/// Copy matching non-empty `sources` into any empty evaluated material slots.
fn fill_empty_slots_from_sources(
    py: Python<'_>,
    slots: &Bound<'_, PyAny>,
    object_slots: &Bound<'_, PyAny>,
    sources: &[Py<PyAny>],
) -> PyResult<()> {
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
    Ok(())
}

/// Remove empty material slots that are not referenced by any polygon.
fn drop_unused_empty_slots(
    py: Python<'_>,
    mesh: &Bound<'_, PyAny>,
    slots: &Bound<'_, PyAny>,
) -> PyResult<()> {
    // Geometry Nodes can leave a slot empty, for example when generated geometry carries
    // materials but the object had none. Drop empty slots that no face uses, as the legacy
    // baker did; Blender shifts higher face indices down with each removed slot.
    let used = used_material_indices(py, mesh, slots.len()?)?;
    for index in (0..slots.len()?).rev() {
        if slots.get_item(index)?.is_none() && !used.contains(&index) {
            pop_material_slot(py, slots, index)?;
        }
    }
    Ok(())
}

/// Pop material slot `index` from `slots`.
fn pop_material_slot(py: Python<'_>, slots: &Bound<'_, PyAny>, index: usize) -> PyResult<()> {
    slots.call_method(
        "pop",
        (),
        Some(&kwargs(py, &[("index", py_usize(py, index))])?),
    )?;
    Ok(())
}

/// Assign an explicit default Principled material to any remaining empty material slots.
fn fill_empty_slots_with_default<'py>(
    bpy: &Bound<'py, PyAny>,
    slots: &Bound<'py, PyAny>,
    object_slots: &Bound<'py, PyAny>,
    default_surface: &mut Option<Bound<'py, PyAny>>,
) -> PyResult<()> {
    // Blender renders faces in a remaining empty slot with its default surface, so bake them
    // from an explicit default Principled material.
    for index in 0..slots.len()? {
        if slots.get_item(index)?.is_none() {
            let default = get_or_create_default_surface(bpy, default_surface)?;
            object_slots.get_item(index)?.setattr("material", default)?;
        }
    }
    Ok(())
}

/// Return the cached default Principled surface material, creating it on first use.
fn get_or_create_default_surface<'a, 'py>(
    bpy: &Bound<'py, PyAny>,
    default_surface: &'a mut Option<Bound<'py, PyAny>>,
) -> PyResult<&'a Bound<'py, PyAny>> {
    match default_surface {
        Some(material) => Ok(material),
        None => Ok(default_surface.insert(new_default_surface(bpy)?)),
    }
}

/// Collect finalized slot materials and validate their Principled shader plans.
fn build_prepared_object(
    py: Python<'_>,
    slots: &Bound<'_, PyAny>,
    object_name: &str,
    spec: &BakeSpec,
) -> PyResult<PreparedObject> {
    let materials = (0..slots.len()?)
        .map(|i| slots.get_item(i).map(Bound::unbind))
        .collect::<PyResult<Vec<_>>>()?;
    let mut plans = Vec::with_capacity(materials.len());
    for (index, material) in materials.iter().enumerate() {
        plans.push(plan_slot_material(
            py,
            material.bind(py),
            index,
            object_name,
            spec,
        )?);
    }
    Ok(PreparedObject { materials, plans })
}

/// Validate one evaluated material slot and collect its Principled BSDF references.
fn plan_slot_material(
    py: Python<'_>,
    material: &Bound<'_, PyAny>,
    index: usize,
    object_name: &str,
    spec: &BakeSpec,
) -> PyResult<MaterialPlan> {
    if material.is_none() {
        return Err(PyValueError::new_err(format!(
            "baking object {object_name:?} has empty evaluated material slot {index}",
        )));
    }
    if !material.getattr("use_nodes")?.extract::<bool>()? {
        return Err(PyValueError::new_err(format!(
            "evaluated bake material on {object_name:?} must use shader nodes",
        )));
    }
    let principled = surface_principled(material)?;
    for entry in &principled {
        validate_principled_links(entry.node.bind(py), spec)?;
    }
    Ok(MaterialPlan { principled })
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
    validate_bake_request(request, spec)?;
    let sources = fetch_source_materials(session, request)?;
    request.cancellation.check()?;
    let prepared = preflight_bake_objects(session, request, spec, &sources)?;
    ensure_texture_output_dir(&request.output_dir.join("textures"))?;
    let paths = run_bake_session(session, request, spec, &prepared)?;
    let artifacts = collect_bake_artifacts(request, paths)?;
    let metadata = bake_metadata(spec);
    Ok(BakeOutput {
        artifacts,
        metadata,
    })
}

/// Validate request-level preconditions and estimated buffer memory before touching Blender.
fn validate_bake_request(request: &GenerationRequest<'_>, spec: &BakeSpec) -> Result<()> {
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
    Ok(())
}

/// Fetch un-evaluated source material references for every object in `request`.
fn fetch_source_materials(
    session: &BlenderSession,
    request: &GenerationRequest<'_>,
) -> Result<Vec<Vec<Py<PyAny>>>> {
    session
        .with_python(|access| {
            let bpy = access.raw_python().import("bpy")?;
            Ok(source_materials_for_request(&bpy, request)?)
        })
        .map_err(backend)
}

/// Realize geometry and prepare shaders for every object in `request`.
fn preflight_bake_objects(
    session: &BlenderSession,
    request: &GenerationRequest<'_>,
    spec: &BakeSpec,
    sources: &[Vec<Py<PyAny>>],
) -> Result<Vec<PreparedObject>> {
    session
        .with_python(|access| {
            let py = access.raw_python();
            let bpy = py.import("bpy")?;
            Ok(realize_and_preflight(py, &bpy, request, spec, sources)?)
        })
        .map_err(backend)
}

/// Ensure `texture_dir` either does not exist (creating it) or is an empty real directory.
fn ensure_texture_output_dir(texture_dir: &Path) -> Result<()> {
    if texture_dir.exists() {
        let texture_metadata = fs::symlink_metadata(texture_dir)?;
        if texture_metadata.file_type().is_symlink()
            || !texture_metadata.is_dir()
            || fs::read_dir(texture_dir)?.next().is_some()
        {
            return Err(invalid(
                "bake texture output directory already exists and is not empty",
            ));
        }
    } else {
        fs::create_dir(texture_dir)?;
    }
    Ok(())
}

/// Execute `bake_objects` inside Python and always restore temporary journaled mutations.
fn run_bake_session(
    session: &BlenderSession,
    request: &GenerationRequest<'_>,
    spec: &BakeSpec,
    prepared: &[PreparedObject],
) -> Result<Vec<String>> {
    let result = session.with_python(|access| {
        let py = access.raw_python();
        let bpy = py.import("bpy")?;
        let mut journal = Vec::<Mutation>::new();
        let result = bake_objects(py, &bpy, request, spec, prepared, &mut journal);
        let cleanup = restore(py, &mut journal);
        match (result, cleanup) {
            (Err(error), _) => Err(error),
            (Ok(Err(error)), _) => Ok(Err(error)),
            (Ok(Ok(_)), Err(error)) => Err(error.into()),
            (Ok(Ok(paths)), Ok(())) => Ok(Ok(paths)),
        }
    });
    result.map_err(backend)?
}

/// Verify written PNG files are nonempty within byte limits and build `ProducedArtifact` entries.
fn collect_bake_artifacts(
    request: &GenerationRequest<'_>,
    paths: Vec<String>,
) -> Result<Vec<ProducedArtifact>> {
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
    Ok(artifacts)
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
    let image_kwargs = bake_image_kwargs(py, map)?;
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

/// Build the `bpy.data.images.new` keyword arguments for an 8-bit RGB bake image.
fn bake_image_kwargs(py: Python<'_>, map: BakeMap) -> PyResult<Bound<'_, PyDict>> {
    let image_kwargs = PyDict::new(py);
    image_kwargs.set_item("alpha", false)?;
    // 8-bit channels, like legacy SimForge: PNG output is 8-bit RGB.
    image_kwargs.set_item("float_buffer", false)?;
    image_kwargs.set_item("is_data", !map.is_color())?;
    Ok(image_kwargs)
}

fn save_bake_image(
    image: &Bound<'_, PyAny>,
    absolute_path: &Path,
    relative_path: &str,
) -> PyResult<()> {
    image.setattr("file_format", "PNG")?;
    image.setattr("filepath_raw", absolute_path.to_string_lossy().as_ref())?;
    image.call_method0("save")?;
    image.setattr("filepath", absolute_path.to_string_lossy().as_ref())?;
    image.call_method0("pack")?;
    image.setattr("filepath", format!("//{relative_path}"))?;
    if !absolute_path.is_file() {
        return Err(PyIOError::new_err(format!(
            "bake did not write {}",
            absolute_path.display()
        )));
    }
    Ok(())
}

/// Configured Cycles and bake-settings handles for `bake_objects`.
struct CyclesBakeSettings<'py> {
    cycles: Bound<'py, PyAny>,
    bake_settings: Bound<'py, PyAny>,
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
    let settings = configure_cycles_bake(bpy)?;
    let objects = bpy.getattr("data")?.getattr("objects")?;
    let mut artifact_paths = Vec::<String>::new();
    let mut source_names = BTreeMap::<usize, String>::new();
    for (object_index, object_spec) in request.recipe.objects.iter().enumerate() {
        if let Err(error) = request.cancellation.check() {
            return Ok(Err(error));
        }
        if let Err(error) = bake_single_object(
            py,
            bpy,
            &settings,
            &objects,
            request,
            spec,
            object_index,
            &object_spec.name,
            &prepared[object_index],
            journal,
            &mut artifact_paths,
            &mut source_names,
        )? {
            return Ok(Err(error));
        }
    }
    Ok(Ok(artifact_paths))
}

/// Configure Cycles CPU rendering and common bake target/pass settings on the active scene.
fn configure_cycles_bake<'py>(bpy: &Bound<'py, PyAny>) -> PyResult<CyclesBakeSettings<'py>> {
    let scene = bpy.getattr("context")?.getattr("scene")?;
    let render = scene.getattr("render")?;
    let cycles = configure_cycles_engine(&scene, &render)?;
    let bake_settings = configure_bake_settings(&render)?;
    Ok(CyclesBakeSettings {
        cycles,
        bake_settings,
    })
}

/// Set the active render engine to Cycles CPU and return the `scene.cycles` settings object.
fn configure_cycles_engine<'py>(
    scene: &Bound<'py, PyAny>,
    render: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let cycles = scene.getattr("cycles")?;
    render.setattr("engine", "CYCLES")?;
    cycles.setattr("device", "CPU")?;
    Ok(cycles)
}

/// Configure image-texture target, color-only pass, and tangent normal space on `render.bake`.
fn configure_bake_settings<'py>(render: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let bake_settings = render.getattr("bake")?;
    bake_settings.setattr("target", "IMAGE_TEXTURES")?;
    bake_settings.setattr("use_pass_color", true)?;
    bake_settings.setattr("use_pass_direct", false)?;
    bake_settings.setattr("use_pass_indirect", false)?;
    bake_settings.setattr("normal_space", "TANGENT")?;
    Ok(bake_settings)
}

/// Bake all requested maps for one object and replace its slot materials with delivered copies.
#[allow(clippy::too_many_arguments)]
fn bake_single_object(
    py: Python<'_>,
    bpy: &Bound<'_, PyAny>,
    settings: &CyclesBakeSettings<'_>,
    objects: &Bound<'_, PyAny>,
    request: &GenerationRequest<'_>,
    spec: &BakeSpec,
    object_index: usize,
    object_name: &str,
    prepared: &PreparedObject,
    journal: &mut Vec<Mutation>,
    artifact_paths: &mut Vec<String>,
    source_names: &mut BTreeMap<usize, String>,
) -> blr::BlResult<Result<()>> {
    let object = objects.get_item(object_name)?;
    let context = bpy.getattr("context")?;
    select_only_active_object(&context, objects, &object)?;
    let PreparedObject { materials, plans } = prepared;
    let principled = unique_principled(plans);
    let mut baked = BTreeMap::new();
    for entry in &spec.maps {
        if let Err(error) = request.cancellation.check() {
            return Ok(Err(error));
        }
        bake_single_map(
            py,
            bpy,
            settings,
            request,
            object_index,
            entry,
            materials,
            &principled,
            journal,
            artifact_paths,
            &mut baked,
        )?;
    }
    if materials.len() != plans.len() {
        return Err(PyValueError::new_err(format!(
            "evaluated material plan count changed for {object_name:?}: {} materials, {} plans",
            materials.len(),
            plans.len()
        ))
        .into());
    }
    deliver_materials(py, &object, prepared, &baked, source_names)?;
    Ok(Ok(()))
}

/// Bake one channel image for `object_index`, restore journaled edits, save it, and record it.
#[allow(clippy::too_many_arguments)]
fn bake_single_map(
    py: Python<'_>,
    bpy: &Bound<'_, PyAny>,
    settings: &CyclesBakeSettings<'_>,
    request: &GenerationRequest<'_>,
    object_index: usize,
    entry: &BakeMapSpec,
    materials: &[Py<PyAny>],
    principled: &[&PrincipledRef],
    journal: &mut Vec<Mutation>,
    artifact_paths: &mut Vec<String>,
    baked: &mut BTreeMap<BakeMap, Py<PyAny>>,
) -> PyResult<()> {
    let map = entry.map;
    let relative_path = format!("textures/object_{object_index:04}_{}.png", map.slug());
    let absolute_path = request.output_dir.join(&relative_path);
    if absolute_path.exists() {
        return Err(PyFileExistsError::new_err(format!(
            "bake output already exists: {}",
            absolute_path.display()
        )));
    }
    settings.cycles.setattr("samples", entry.samples)?;
    settings
        .bake_settings
        .setattr("margin", entry.effective_margin())?;
    let image = new_bake_image(py, bpy, object_index, entry)?;
    attach_bake_image_nodes(py, materials, &image, journal)?;
    run_map_bake_pass(py, bpy, map, principled, journal)?;
    restore(py, journal)?;
    save_bake_image(&image, &absolute_path, &relative_path)?;
    artifact_paths.push(relative_path);
    baked.insert(map, image.unbind());
    Ok(())
}

/// Add and activate a temporary `ShaderNodeTexImage` targeting `image` on each slot material.
fn attach_bake_image_nodes(
    py: Python<'_>,
    materials: &[Py<PyAny>],
    image: &Bound<'_, PyAny>,
    journal: &mut Vec<Mutation>,
) -> PyResult<()> {
    for material in materials {
        attach_bake_image_to_material(material.bind(py), image, journal)?;
    }
    Ok(())
}

/// Add and select a journaled `ShaderNodeTexImage` targeting `image` on one material.
fn attach_bake_image_to_material(
    material: &Bound<'_, PyAny>,
    image: &Bound<'_, PyAny>,
    journal: &mut Vec<Mutation>,
) -> PyResult<()> {
    ensure_material_uses_nodes(material)?;
    let nodes = material.getattr("node_tree")?.getattr("nodes")?;
    let node = nodes.call_method1("new", ("ShaderNodeTexImage",))?;
    journal.push(Mutation::Node {
        nodes: nodes.clone().unbind(),
        node: node.clone().unbind(),
    });
    node.setattr("image", image)?;
    node.setattr("select", true)?;
    nodes.setattr("active", &node)?;
    Ok(())
}

/// Prepare any channel-specific shader overrides and invoke the Cycles bake pass for `map`.
fn run_map_bake_pass(
    py: Python<'_>,
    bpy: &Bound<'_, PyAny>,
    map: BakeMap,
    principled: &[&PrincipledRef],
    journal: &mut Vec<Mutation>,
) -> PyResult<()> {
    match map {
        BakeMap::BaseColor => {
            prepare_base_color(py, principled, journal)?;
            bake_pass(py, bpy, "DIFFUSE", true)
        }
        BakeMap::Roughness => bake_pass(py, bpy, "ROUGHNESS", false),
        BakeMap::Normal => bake_pass(py, bpy, "NORMAL", false),
        BakeMap::Metallic => {
            prepare_metallic(py, principled, journal)?;
            bake_pass(py, bpy, "EMIT", false)
        }
        BakeMap::Emission => bake_pass(py, bpy, "EMIT", false),
    }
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
        let delivery = get_or_create_delivery(
            py,
            source,
            &plan.principled,
            baked,
            &mut deliveries,
            source_names,
        )?;
        object
            .getattr("material_slots")?
            .get_item(slot_index)?
            .setattr("material", &delivery)?;
    }
    Ok(())
}

/// Return the existing delivered material for `source`, or create and wire a new copy.
fn get_or_create_delivery<'py>(
    py: Python<'py>,
    source: &Bound<'py, PyAny>,
    principled: &[PrincipledRef],
    baked: &BTreeMap<BakeMap, Py<PyAny>>,
    deliveries: &mut BTreeMap<usize, Bound<'py, PyAny>>,
    source_names: &mut BTreeMap<usize, String>,
) -> PyResult<Bound<'py, PyAny>> {
    let pointer: usize = source.call_method0("as_pointer")?.extract()?;
    match deliveries.entry(pointer) {
        Entry::Occupied(entry) => Ok(entry.get().clone()),
        Entry::Vacant(entry) => {
            let delivery = source.call_method0("copy")?;
            take_source_name(source, pointer, &delivery, source_names)?;
            wire_delivery_material(py, &delivery, principled, baked)?;
            Ok(entry.insert(delivery).clone())
        }
    }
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
fn backend(error: impl fmt::Display) -> Error {
    Error::Backend(error.to_string())
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::os::unix::fs as unix_fs;

    use super::*;

    #[test]
    fn texture_output_dir_must_be_new_or_an_empty_real_directory() -> io::Result<()> {
        let root = tempfile::tempdir()?;
        let created = root.path().join("created");
        ensure_texture_output_dir(&created).expect("a missing directory is created");
        assert!(created.is_dir(), "the texture directory now exists");
        ensure_texture_output_dir(&created).expect("an empty directory is reused");

        fs::write(created.join("stale.png"), b"png")?;
        let file = root.path().join("file");
        fs::write(&file, b"not a directory")?;
        let empty = root.path().join("empty");
        fs::create_dir(&empty)?;
        let link = root.path().join("link");
        unix_fs::symlink(&empty, &link)?;
        for (rejected, why) in [
            (&created, "a nonempty directory"),
            (&file, "a regular file"),
            (&link, "a symlink to an empty directory"),
        ] {
            let error = ensure_texture_output_dir(rejected)
                .expect_err("only a new or empty real directory is accepted")
                .to_string();
            assert!(
                error.contains("already exists and is not empty"),
                "{why}: {error}"
            );
        }
        assert!(
            fs::read_dir(&empty)?.next().is_none(),
            "rejection writes nothing through the symlink"
        );
        Ok(())
    }
}
