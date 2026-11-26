//! Translation of a portable graph into a Blender Geometry Nodes modifier.

use std::collections::{BTreeMap, BTreeSet};
use std::{array, result, slice};

use super::generator::{self, BlenderGenerator};
use super::materials;
use blr::GeometryNodeTree;
use blr::blr_sys::PyObjectBase;
use blr::error::BlError;
use blr::pyo3::exceptions::PyValueError;
use blr::pyo3::prelude::*;
use blr::runtime::SessionAccess;
use blr::types::nodes::{NodeTreeExt, NodeTreeInterfaceExt, NodeTreeNewExt};
use simforge_core::{Material, Result, Seed, Transform};
use simforge_graph::{Graph, GraphLimits, Operation};

/// Links Blender keeps on an output socket or a multi-input socket. Adding one more removes
/// them all.
const MAX_SOCKET_LINKS: usize = 4095;

struct GeometryTreeParts<'py> {
    tree: GeometryNodeTree,
    nodes: Bound<'py, PyAny>,
    links: Bound<'py, PyAny>,
    group_out: Bound<'py, PyAny>,
}

struct TreeContext<'a, 'py> {
    py: Python<'py>,
    nodes: &'a Bound<'py, PyAny>,
    links: &'a Bound<'py, PyAny>,
}

impl BlenderGenerator {
    // Node construction order is significant to Blender's graph evaluation.
    pub(super) fn add_geometry_nodes(
        &self,
        name: &str,
        graph: &Graph,
        transform: Transform,
        graph_limits: &GraphLimits,
        object_seed: Seed,
        material: Option<Material>,
    ) -> Result<()> {
        self.session
            .run(|access| {
                build_geometry_nodes(
                    access,
                    name,
                    graph,
                    transform,
                    graph_limits,
                    object_seed,
                    material,
                )
            })
            .map_err(generator::backend)
    }
}

fn build_geometry_nodes(
    access: SessionAccess<'_, '_>,
    name: &str,
    graph: &Graph,
    transform: Transform,
    graph_limits: &GraphLimits,
    object_seed: Seed,
    material: Option<Material>,
) -> result::Result<(), BlError> {
    let py = access.raw_python();
    let bpy = py.import("bpy")?;
    let obj = create_geometry_object(&bpy, name)?;
    let parts = setup_geometry_tree(access, py, name)?;
    let ctx = TreeContext {
        py,
        nodes: &parts.nodes,
        links: &parts.links,
    };
    let reachable_nodes = collect_reachable_nodes(graph, graph_limits)?;
    let outputs = build_reachable_nodes(&ctx, graph, reachable_nodes, object_seed)?;
    let out = outputs
        .get(&graph.output)
        .ok_or_else(|| PyValueError::new_err("graph output has no geometry socket"))?;
    let final_output = attach_optional_material(&ctx, &bpy, &obj, name, out, material)?;
    let tree_py = parts.tree.__pyo3_obj().bind(py);
    finalize_modifier(
        &ctx,
        &obj,
        tree_py,
        &parts.group_out,
        &final_output,
        transform,
    )?;
    Ok(())
}

/// Creates an empty Blender mesh object and links it to the active scene collection.
fn create_geometry_object<'py>(bpy: &Bound<'py, PyAny>, name: &str) -> PyResult<Bound<'py, PyAny>> {
    let data = bpy.getattr("data")?;
    let mesh = data
        .getattr("meshes")?
        .call_method1("new", (format!("{name}Source"),))?;
    let obj = data.getattr("objects")?.call_method1("new", (name, mesh))?;
    bpy.getattr("context")?
        .getattr("collection")?
        .getattr("objects")?
        .call_method1("link", (&obj,))?;
    Ok(obj)
}

fn create_geometry_tree(
    access: SessionAccess<'_, '_>,
    name: &str,
) -> result::Result<GeometryNodeTree, BlError> {
    let tree = GeometryNodeTree::new(access, &format!("{name}Geometry"))?;
    let interface = tree
        .group_interface(access)?
        .ok_or_else(|| BlError::ValueError("geometry node tree has no interface".into()))?;
    interface.add_geometry_io(access)?;
    Ok(tree)
}

fn setup_geometry_tree<'py>(
    access: SessionAccess<'_, '_>,
    py: Python<'py>,
    name: &str,
) -> result::Result<GeometryTreeParts<'py>, BlError> {
    let tree = create_geometry_tree(access, name)?;
    let tree_py = tree.__pyo3_obj().bind(py);
    let nodes = tree_py.getattr("nodes")?;
    let links = tree_py.getattr("links")?;
    new_node(&nodes, "NodeGroupInput")?;
    let group_out = new_node(&nodes, "NodeGroupOutput")?;
    Ok(GeometryTreeParts {
        tree,
        nodes,
        links,
        group_out,
    })
}

/// Validates `graph` and returns reachable node IDs in topological evaluation order.
fn collect_reachable_nodes(graph: &Graph, graph_limits: &GraphLimits) -> PyResult<Vec<String>> {
    let analysis = graph
        .validate(graph_limits)
        .map_err(|e| PyErr::new::<PyValueError, _>(e.to_string()))?;
    let mut reachable = BTreeSet::new();
    // Each use of a node as an input is one link from its output socket.
    let mut uses = BTreeMap::<&str, usize>::new();
    let mut pending = vec![graph.output.as_str()];
    while let Some(node_key) = pending.pop() {
        if !reachable.insert(node_key) {
            continue;
        }
        let inputs = match &graph.nodes[node_key] {
            Operation::Transform { input, .. } | Operation::NoiseDisplace { input, .. } => {
                slice::from_ref(input)
            }
            Operation::Join { inputs } => inputs.as_slice(),
            Operation::Cube { .. }
            | Operation::Grid { .. }
            | Operation::UvSphere { .. }
            | Operation::Cylinder { .. }
            | Operation::Cone { .. } => &[],
            _ => {
                return Err(PyValueError::new_err(format!(
                    "unsupported Blender graph operation: {:?}",
                    graph.nodes[node_key]
                )));
            }
        };
        if inputs.len() > MAX_SOCKET_LINKS {
            return Err(PyValueError::new_err(format!(
                "Join node {node_key:?} has {} inputs; Blender keeps at most \
                 {MAX_SOCKET_LINKS} links on one socket",
                inputs.len()
            )));
        }
        for input in inputs {
            let count = uses.entry(input).or_default();
            *count += 1;
            if *count > MAX_SOCKET_LINKS {
                return Err(PyValueError::new_err(format!(
                    "node {input:?} is an input more than {MAX_SOCKET_LINKS} times; Blender \
                     keeps at most that many links on one socket"
                )));
            }
            pending.push(input);
        }
    }
    Ok(analysis
        .order
        .into_iter()
        .filter(|id| reachable.contains(id.as_str()))
        .collect())
}

/// Evaluates `reachable_nodes` in order and returns a map of node ID to output socket.
fn build_reachable_nodes(
    ctx: &TreeContext<'_, '_>,
    graph: &Graph,
    reachable_nodes: Vec<String>,
    object_seed: Seed,
) -> PyResult<BTreeMap<String, Py<PyAny>>> {
    let mut outputs = BTreeMap::new();
    for node_key in reachable_nodes {
        let op = &graph.nodes[&node_key];
        let socket = build_operation_node(ctx, &node_key, op, object_seed, &outputs)?;
        outputs.insert(node_key, socket);
    }
    Ok(outputs)
}

fn build_operation_node(
    ctx: &TreeContext<'_, '_>,
    node_key: &str,
    op: &Operation,
    object_seed: Seed,
    outputs: &BTreeMap<String, Py<PyAny>>,
) -> PyResult<Py<PyAny>> {
    match op {
        Operation::Cube { size } => build_cube_node(ctx.nodes, *size),
        Operation::Grid { size, subdivisions } => build_grid_node(ctx.nodes, *size, *subdivisions),
        Operation::UvSphere {
            radius,
            segments,
            rings,
        } => build_uv_sphere_node(ctx.nodes, *radius, *segments, *rings),
        Operation::Cylinder {
            radius,
            depth,
            segments,
        } => build_cylinder_node(ctx.nodes, *radius, *depth, *segments),
        Operation::Cone {
            radius,
            depth,
            segments,
        } => build_cone_node(ctx, *radius, *depth, *segments),
        Operation::Transform {
            input,
            translation,
            rotation_xyz,
            scale,
        } => build_transform_node(ctx, &outputs[input], *translation, *rotation_xyz, *scale),
        Operation::Join { inputs } => build_join_node(ctx, inputs, outputs),
        Operation::NoiseDisplace {
            input,
            amplitude,
            frequency,
            seed: operation_seed,
        } => build_noise_displace_node(
            ctx,
            &outputs[input],
            object_seed.derive(node_key, *operation_seed),
            *amplitude,
            *frequency,
        ),
        _ => Err(PyValueError::new_err(format!(
            "unsupported Blender graph operation: {op:?}"
        ))),
    }
}

fn build_cube_node(nodes: &Bound<'_, PyAny>, size: [f64; 3]) -> PyResult<Py<PyAny>> {
    let node = new_node(nodes, "GeometryNodeMeshCube")?;
    set_vector(&node.getattr("inputs")?, "Size", size)?;
    output_socket(&node, "Mesh")
}

fn build_grid_node(
    nodes: &Bound<'_, PyAny>,
    size: [f64; 2],
    subdivisions: [u32; 2],
) -> PyResult<Py<PyAny>> {
    let node = new_node(nodes, "GeometryNodeMeshGrid")?;
    let inputs = node.getattr("inputs")?;
    set_float(&inputs, "Size X", size[0])?;
    set_float(&inputs, "Size Y", size[1])?;
    set_int(&inputs, "Vertices X", i64::from(subdivisions[0]) + 1)?;
    set_int(&inputs, "Vertices Y", i64::from(subdivisions[1]) + 1)?;
    output_socket(&node, "Mesh")
}

fn build_uv_sphere_node(
    nodes: &Bound<'_, PyAny>,
    radius: f64,
    segments: u32,
    rings: u32,
) -> PyResult<Py<PyAny>> {
    let node = new_node(nodes, "GeometryNodeMeshUVSphere")?;
    let inputs = node.getattr("inputs")?;
    set_int(&inputs, "Segments", i64::from(segments))?;
    set_int(&inputs, "Rings", i64::from(rings))?;
    set_float(&inputs, "Radius", radius)?;
    output_socket(&node, "Mesh")
}

fn build_cylinder_node(
    nodes: &Bound<'_, PyAny>,
    radius: f64,
    depth: f64,
    segments: u32,
) -> PyResult<Py<PyAny>> {
    let node = new_node(nodes, "GeometryNodeMeshCylinder")?;
    let inputs = node.getattr("inputs")?;
    set_primitive_segments(&inputs, "Vertices", segments)?;
    set_int(&inputs, "Side Segments", 1)?;
    set_int(&inputs, "Fill Segments", 1)?;
    set_primitive_dimension(&inputs, "Radius", radius)?;
    set_primitive_dimension(&inputs, "Depth", depth)?;
    set_primitive_fill_type(&node)?;
    output_socket(&node, "Mesh")
}

/// Builds a Z-centered `GeometryNodeMeshCone` subgraph and returns its `Geometry` socket.
fn build_cone_node(
    ctx: &TreeContext<'_, '_>,
    radius: f64,
    depth: f64,
    segments: u32,
) -> PyResult<Py<PyAny>> {
    let node = new_node(ctx.nodes, "GeometryNodeMeshCone")?;
    configure_cone_inputs(&node, radius, depth, segments)?;
    let center_base = new_node(ctx.nodes, "GeometryNodeTransform")?;
    link_named_sockets(ctx, &node, "Mesh", &center_base, "Geometry")?;
    set_cone_centering(&center_base.getattr("inputs")?, depth)?;
    output_socket(&center_base, "Geometry")
}

fn configure_cone_inputs(
    node: &Bound<'_, PyAny>,
    radius: f64,
    depth: f64,
    segments: u32,
) -> PyResult<()> {
    let inputs = node.getattr("inputs")?;
    set_primitive_segments(&inputs, "Vertices", segments)?;
    set_int(&inputs, "Side Segments", 1)?;
    set_int(&inputs, "Fill Segments", 1)?;
    set_float(&inputs, "Radius Top", 0.0)?;
    set_primitive_dimension(&inputs, "Radius Bottom", radius)?;
    set_primitive_dimension(&inputs, "Depth", depth)?;
    set_primitive_fill_type(node)
}

fn build_transform_node(
    ctx: &TreeContext<'_, '_>,
    input: &Py<PyAny>,
    translation: [f64; 3],
    rotation_xyz: [f64; 3],
    scale: [f64; 3],
) -> PyResult<Py<PyAny>> {
    let node = new_node(ctx.nodes, "GeometryNodeTransform")?;
    link_output_to_input(ctx, input, &node, "Geometry")?;
    let inputs = node.getattr("inputs")?;
    set_vector(&inputs, "Translation", translation)?;
    set_vector(&inputs, "Rotation", rotation_xyz)?;
    set_vector(&inputs, "Scale", scale)?;
    output_socket(&node, "Geometry")
}

fn build_join_node(
    ctx: &TreeContext<'_, '_>,
    input_ids: &[String],
    outputs: &BTreeMap<String, Py<PyAny>>,
) -> PyResult<Py<PyAny>> {
    let node = new_node(ctx.nodes, "GeometryNodeJoinGeometry")?;
    let mut linked = BTreeSet::new();
    for input in input_ids {
        if linked.insert(input) {
            link_output_to_input(ctx, &outputs[input], &node, "Geometry")?;
        } else {
            // Blender keeps one link from an output to this socket, so a repeated input
            // passes through an identity transform, whose output is a socket of its own.
            let copy = build_transform_node(ctx, &outputs[input], [0.0; 3], [0.0; 3], [1.0; 3])?;
            link_output_to_input(ctx, &copy, &node, "Geometry")?;
        }
    }
    output_socket(&node, "Geometry")
}

fn build_noise_displace_node(
    ctx: &TreeContext<'_, '_>,
    input: &Py<PyAny>,
    node_seed: Seed,
    amplitude: f64,
    frequency: f64,
) -> PyResult<Py<PyAny>> {
    let amplitude_node = build_noise_amplitude(ctx, node_seed, amplitude, frequency)?;
    let normal = new_node(ctx.nodes, "GeometryNodeInputNormal")?;
    let scaled_normal = new_node(ctx.nodes, "ShaderNodeVectorMath")?;
    scaled_normal.setattr("operation", "SCALE")?;
    link_named_sockets(ctx, &normal, "Normal", &scaled_normal, "Vector")?;
    link_named_sockets(ctx, &amplitude_node, "Value", &scaled_normal, "Scale")?;
    let node = new_node(ctx.nodes, "GeometryNodeSetPosition")?;
    link_output_to_input(ctx, input, &node, "Geometry")?;
    link_named_sockets(ctx, &scaled_normal, "Vector", &node, "Offset")?;
    output_socket(&node, "Geometry")
}

/// Builds the seeded noise-to-amplitude scalar chain and returns its final `ShaderNodeMath` node.
fn build_noise_amplitude<'py>(
    ctx: &TreeContext<'_, 'py>,
    node_seed: Seed,
    amplitude: f64,
    frequency: f64,
) -> PyResult<Bound<'py, PyAny>> {
    let noise = build_seeded_noise_node(ctx, node_seed, frequency)?;
    let fac = output_socket(&noise, "Fac")?;
    let centered = add_scalar_math_node(ctx, "SUBTRACT", &fac, 0.5)?;
    let centered_val = output_socket(&centered, "Value")?;
    let doubled = add_scalar_math_node(ctx, "MULTIPLY", &centered_val, 2.0)?;
    let doubled_val = output_socket(&doubled, "Value")?;
    add_scalar_math_node(ctx, "MULTIPLY", &doubled_val, amplitude)
}

/// Builds a seeded `ShaderNodeTexNoise` node offset by `node_seed`.
fn build_seeded_noise_node<'py>(
    ctx: &TreeContext<'_, 'py>,
    node_seed: Seed,
    frequency: f64,
) -> PyResult<Bound<'py, PyAny>> {
    let position = new_node(ctx.nodes, "GeometryNodeInputPosition")?;
    let offset = new_node(ctx.nodes, "ShaderNodeVectorMath")?;
    offset.setattr("operation", "ADD")?;
    offset
        .getattr("inputs")?
        .get_item(1)?
        .setattr("default_value", seed_offset(node_seed))?;
    link_named_sockets(ctx, &position, "Position", &offset, "Vector")?;
    let noise = new_node(ctx.nodes, "ShaderNodeTexNoise")?;
    set_float(&noise.getattr("inputs")?, "Scale", frequency)?;
    link_named_sockets(ctx, &offset, "Vector", &noise, "Vector")?;
    Ok(noise)
}

fn add_scalar_math_node<'py>(
    ctx: &TreeContext<'_, 'py>,
    operation: &str,
    lhs: &Py<PyAny>,
    rhs: f64,
) -> PyResult<Bound<'py, PyAny>> {
    let node = new_node(ctx.nodes, "ShaderNodeMath")?;
    node.setattr("operation", operation)?;
    let slot_0 = input_socket_at(&node, 0)?;
    link_socket(ctx.py, ctx.links, lhs, slot_0)?;
    node.getattr("inputs")?
        .get_item(1)?
        .setattr("default_value", rhs)?;
    Ok(node)
}

/// Applies `material` to `obj` and inserts a `GeometryNodeSetMaterial` node if present.
fn attach_optional_material(
    ctx: &TreeContext<'_, '_>,
    bpy: &Bound<'_, PyAny>,
    obj: &Bound<'_, PyAny>,
    name: &str,
    out: &Py<PyAny>,
    material: Option<Material>,
) -> PyResult<Py<PyAny>> {
    let Some(material) = material else {
        return Ok(out.clone_ref(ctx.py));
    };
    let blender_material =
        materials::make_material(bpy, &format!("SimForgeMaterial_{name}"), material)?;
    obj.getattr("data")?
        .getattr("materials")?
        .call_method1("append", (&blender_material,))?;
    let set_material = new_node(ctx.nodes, "GeometryNodeSetMaterial")?;
    link_output_to_input(ctx, out, &set_material, "Geometry")?;
    set_material
        .getattr("inputs")?
        .get_item("Material")?
        .setattr("default_value", &blender_material)?;
    output_socket(&set_material, "Geometry")
}

/// Links `final_output` to `group_out`, binds the Geometry Nodes modifier, and sets `transform`.
fn finalize_modifier(
    ctx: &TreeContext<'_, '_>,
    obj: &Bound<'_, PyAny>,
    tree_py: &Bound<'_, PyAny>,
    group_out: &Bound<'_, PyAny>,
    final_output: &Py<PyAny>,
    transform: Transform,
) -> PyResult<()> {
    link_output_to_input(ctx, final_output, group_out, "Geometry")?;
    let modifier = obj
        .getattr("modifiers")?
        .call_method1("new", ("SimForgeGeometry", "NODES"))?;
    modifier.setattr("node_group", tree_py)?;
    generator::set_object_transform(obj, transform)
}

fn new_node<'py>(nodes: &Bound<'py, PyAny>, node_type: &str) -> PyResult<Bound<'py, PyAny>> {
    nodes.call_method1("new", (node_type,))
}

fn input_socket_at(node: &Bound<'_, PyAny>, index: usize) -> PyResult<Py<PyAny>> {
    Ok(node.getattr("inputs")?.get_item(index)?.unbind())
}

fn input_socket(node: &Bound<'_, PyAny>, name: &str) -> PyResult<Py<PyAny>> {
    Ok(node.getattr("inputs")?.get_item(name)?.unbind())
}

fn output_socket(node: &Bound<'_, PyAny>, name: &str) -> PyResult<Py<PyAny>> {
    Ok(node.getattr("outputs")?.get_item(name)?.unbind())
}

fn link_named_sockets(
    ctx: &TreeContext<'_, '_>,
    from_node: &Bound<'_, PyAny>,
    from_socket: &str,
    to_node: &Bound<'_, PyAny>,
    to_socket: &str,
) -> PyResult<()> {
    let output = output_socket(from_node, from_socket)?;
    let input = input_socket(to_node, to_socket)?;
    link_socket(ctx.py, ctx.links, &output, input)
}

fn link_output_to_input(
    ctx: &TreeContext<'_, '_>,
    output: &Py<PyAny>,
    to_node: &Bound<'_, PyAny>,
    to_socket: &str,
) -> PyResult<()> {
    let input = input_socket(to_node, to_socket)?;
    link_socket(ctx.py, ctx.links, output, input)
}

fn set_vector(inputs: &Bound<'_, PyAny>, name: &str, value: [f64; 3]) -> PyResult<()> {
    inputs.get_item(name)?.setattr("default_value", value)
}
fn set_float(inputs: &Bound<'_, PyAny>, name: &str, value: f64) -> PyResult<()> {
    inputs.get_item(name)?.setattr("default_value", value)
}
fn set_int(inputs: &Bound<'_, PyAny>, name: &str, value: i64) -> PyResult<()> {
    inputs.get_item(name)?.setattr("default_value", value)
}

fn set_primitive_segments(inputs: &Bound<'_, PyAny>, name: &str, value: u32) -> PyResult<()> {
    let socket = inputs.get_item(name)?;
    socket.setattr("default_value", i64::from(value))?;
    let actual = socket.getattr("default_value")?.extract::<i64>()?;
    if actual != i64::from(value) {
        return Err(PyValueError::new_err(format!(
            "Blender primitive socket {name:?} retained {actual} segments, requested {value}"
        )));
    }
    Ok(())
}

fn set_primitive_fill_type(node: &Bound<'_, PyAny>) -> PyResult<()> {
    node.setattr("fill_type", "TRIANGLE_FAN")?;
    let actual = node.getattr("fill_type")?.extract::<String>()?;
    if actual != "TRIANGLE_FAN" {
        return Err(PyValueError::new_err(format!(
            "Blender primitive fill_type retained {actual:?}, requested \"TRIANGLE_FAN\""
        )));
    }
    Ok(())
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::float_cmp,
    reason = "Blender sockets store float32; exact readback confirms the requested quantized value was retained"
)]
fn set_primitive_dimension(inputs: &Bound<'_, PyAny>, name: &str, value: f64) -> PyResult<()> {
    let expected = value as f32;
    if !value.is_finite() || !expected.is_finite() || expected <= 0.0 {
        return Err(PyValueError::new_err(format!(
            "Blender primitive dimension {name:?} must be a positive finite float32; requested {value}"
        )));
    }
    let socket = inputs.get_item(name)?;
    socket.setattr("default_value", value)?;
    let actual = socket.getattr("default_value")?.extract::<f32>()?;
    if actual != expected {
        return Err(PyValueError::new_err(format!(
            "Blender primitive socket {name:?} retained {actual:?}, expected float32 value {expected:?}"
        )));
    }
    Ok(())
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::float_cmp,
    reason = "Blender sockets store float32; exact readback confirms the requested quantized value was retained"
)]
fn set_cone_centering(inputs: &Bound<'_, PyAny>, depth: f64) -> PyResult<()> {
    let half_depth = (depth as f32) / 2.0;
    if !half_depth.is_finite() || half_depth == 0.0 {
        return Err(PyValueError::new_err(format!(
            "Blender cone half-depth must be a nonzero finite float32; requested depth {depth}"
        )));
    }
    let expected = [0.0_f32, 0.0, -half_depth];
    let socket = inputs.get_item("Translation")?;
    socket.setattr("default_value", [0.0, 0.0, f64::from(-half_depth)])?;
    let actual = socket.getattr("default_value")?.extract::<[f32; 3]>()?;
    if actual != expected {
        return Err(PyValueError::new_err(format!(
            "Blender cone centering translation retained {actual:?}, expected float32 value {expected:?}"
        )));
    }
    Ok(())
}

fn seed_offset(seed: Seed) -> [f64; 3] {
    array::from_fn(|axis| seed.unit_f64("blender-noise-coordinate", axis as u64) * 1000.0)
}
/// Link `output` to `input` in a node tree's `links`.
#[allow(clippy::needless_pass_by_value)]
fn link_socket(
    py: Python<'_>,
    links: &Bound<'_, PyAny>,
    output: &Py<PyAny>,
    input: Py<PyAny>,
) -> PyResult<()> {
    links
        .call_method1("new", (output.bind(py), input.bind(py)))
        .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A graph whose output joins `inputs` cubes.
    fn join_graph(inputs: usize) -> Graph {
        let names = (0..inputs).map(|index| format!("cube{index}"));
        let mut nodes = names
            .clone()
            .map(|name| {
                (
                    name,
                    serde_json::json!({"op": "Cube", "size": [1.0, 1.0, 1.0]}),
                )
            })
            .collect::<serde_json::Map<_, _>>();
        let inputs = names.collect::<Vec<_>>();
        nodes.insert(
            "join".into(),
            serde_json::json!({"op": "Join", "inputs": inputs}),
        );
        serde_json::from_value(serde_json::json!({
            "schema_version": 1,
            "nodes": nodes,
            "output": "join",
        }))
        .expect("graph fixture")
    }

    /// A graph whose output joins two Joins that use one cube `first` and `second` times.
    fn shared_cube_graph(first: usize, second: usize) -> Graph {
        serde_json::from_value(serde_json::json!({
            "schema_version": 1,
            "nodes": {
                "cube": {"op": "Cube", "size": [1.0, 1.0, 1.0]},
                "first": {"op": "Join", "inputs": vec!["cube"; first]},
                "second": {"op": "Join", "inputs": vec!["cube"; second]},
                "join": {"op": "Join", "inputs": ["first", "second"]},
            },
            "output": "join",
        }))
        .expect("graph fixture")
    }

    #[test]
    fn join_width_is_limited_to_what_blender_links() {
        let limits = GraphLimits::default();
        assert!(
            collect_reachable_nodes(&join_graph(MAX_SOCKET_LINKS), &limits).is_ok(),
            "a Join at the limit is built"
        );
        assert!(
            collect_reachable_nodes(&join_graph(MAX_SOCKET_LINKS + 1), &limits).is_err(),
            "one more input would make Blender drop every link"
        );
    }

    #[test]
    fn uses_of_one_output_are_limited_to_what_blender_links() {
        let limits = GraphLimits::default();
        assert!(
            collect_reachable_nodes(&shared_cube_graph(MAX_SOCKET_LINKS - 1, 1), &limits).is_ok(),
            "an output at the limit keeps its links"
        );
        assert!(
            collect_reachable_nodes(&shared_cube_graph(MAX_SOCKET_LINKS - 1, 2), &limits).is_err(),
            "one more use would make Blender drop every link from the cube"
        );
    }
}
