//! Translation of a portable graph into a Blender Geometry Nodes modifier.

use std::collections::{BTreeMap, BTreeSet};

use blr::GeometryNodeTree;
use blr::blr_sys::PyObjectBase;
use blr::error::BlError;
use blr::pyo3;
use blr::pyo3::prelude::*;
use blr::types::nodes::{NodeTreeExt, NodeTreeInterfaceExt, NodeTreeNewExt};
use simforge_core::{Material, Result, Seed, Transform};
use simforge_graph::{Graph, GraphLimits, Operation};

use super::materials::make_material;
use super::{BlenderGenerator, backend, set_object_transform};

impl BlenderGenerator {
    // Node construction order is significant to Blender's graph evaluation.
    #[allow(clippy::too_many_lines)]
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
            .with_python(|access| {
                let py = access.raw_python();
                let bpy = py.import("bpy")?;
                let data = bpy.getattr("data")?;
                let mesh = data
                    .getattr("meshes")?
                    .call_method1("new", (format!("{name}Source"),))?;
                let obj = data.getattr("objects")?.call_method1("new", (name, mesh))?;
                bpy.getattr("context")?
                    .getattr("collection")?
                    .getattr("objects")?
                    .call_method1("link", (&obj,))?;

                let tree = GeometryNodeTree::new(access, &format!("{name}Geometry"))?;
                let interface = tree.group_interface(access)?.ok_or_else(|| {
                    BlError::ValueError("geometry node tree has no interface".into())
                })?;
                interface.add_geometry_io(access)?;
                let tree_py = tree.__pyo3_obj().bind(py);
                let nodes = tree_py.getattr("nodes")?;
                let links = tree_py.getattr("links")?;
                let group_in = nodes.call_method1("new", ("NodeGroupInput",))?;
                let group_out = nodes.call_method1("new", ("NodeGroupOutput",))?;
                let bpy = py.import("bpy")?;
                let mut outputs = BTreeMap::new();
                let analysis = graph
                    .validate(graph_limits)
                    .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
                let mut reachable = BTreeSet::new();
                let mut pending = vec![graph.output.as_str()];
                while let Some(node_key) = pending.pop() {
                    if !reachable.insert(node_key) {
                        continue;
                    }
                    match &graph.nodes[node_key] {
                        Operation::Transform { input, .. }
                        | Operation::NoiseDisplace { input, .. } => pending.push(input),
                        Operation::Join { inputs } => {
                            pending.extend(inputs.iter().map(String::as_str));
                        }
                        Operation::Cube { .. }
                        | Operation::Grid { .. }
                        | Operation::UvSphere { .. }
                        | Operation::Cylinder { .. }
                        | Operation::Cone { .. } => {}
                        _ => {
                            return Err(pyo3::exceptions::PyValueError::new_err(format!(
                                "unsupported Blender graph operation: {:?}",
                                graph.nodes[node_key]
                            ))
                            .into());
                        }
                    }
                }
                let reachable_nodes = analysis
                    .order
                    .into_iter()
                    .filter(|id| reachable.contains(id.as_str()));
                for node_key in reachable_nodes {
                    let op = &graph.nodes[&node_key];
                    match op {
                        Operation::Cube { size } => {
                            let node = nodes.call_method1("new", ("GeometryNodeMeshCube",))?;
                            set_vector(&node.getattr("inputs")?, "Size", *size)?;
                            outputs.insert(
                                node_key,
                                node.getattr("outputs")?.get_item("Mesh")?.unbind(),
                            );
                        }
                        Operation::Grid { size, subdivisions } => {
                            let node = nodes.call_method1("new", ("GeometryNodeMeshGrid",))?;
                            set_float(&node.getattr("inputs")?, "Size X", size[0])?;
                            set_float(&node.getattr("inputs")?, "Size Y", size[1])?;
                            set_int(
                                &node.getattr("inputs")?,
                                "Vertices X",
                                i64::from(subdivisions[0]) + 1,
                            )?;
                            set_int(
                                &node.getattr("inputs")?,
                                "Vertices Y",
                                i64::from(subdivisions[1]) + 1,
                            )?;
                            outputs.insert(
                                node_key,
                                node.getattr("outputs")?.get_item("Mesh")?.unbind(),
                            );
                        }
                        Operation::UvSphere {
                            radius,
                            segments,
                            rings,
                        } => {
                            let node = nodes.call_method1("new", ("GeometryNodeMeshUVSphere",))?;
                            set_int(&node.getattr("inputs")?, "Segments", i64::from(*segments))?;
                            set_int(&node.getattr("inputs")?, "Rings", i64::from(*rings))?;
                            set_float(&node.getattr("inputs")?, "Radius", *radius)?;
                            outputs.insert(
                                node_key,
                                node.getattr("outputs")?.get_item("Mesh")?.unbind(),
                            );
                        }
                        Operation::Cylinder {
                            radius,
                            depth,
                            segments,
                        } => {
                            let node = nodes.call_method1("new", ("GeometryNodeMeshCylinder",))?;
                            let inputs = node.getattr("inputs")?;
                            set_primitive_segments(&inputs, "Vertices", *segments)?;
                            set_int(&inputs, "Side Segments", 1)?;
                            set_int(&inputs, "Fill Segments", 1)?;
                            set_primitive_dimension(&inputs, "Radius", *radius)?;
                            set_primitive_dimension(&inputs, "Depth", *depth)?;
                            set_primitive_fill_type(&node)?;
                            outputs.insert(
                                node_key,
                                node.getattr("outputs")?.get_item("Mesh")?.unbind(),
                            );
                        }
                        Operation::Cone {
                            radius,
                            depth,
                            segments,
                        } => {
                            let node = nodes.call_method1("new", ("GeometryNodeMeshCone",))?;
                            let inputs = node.getattr("inputs")?;
                            set_primitive_segments(&inputs, "Vertices", *segments)?;
                            set_int(&inputs, "Side Segments", 1)?;
                            set_int(&inputs, "Fill Segments", 1)?;
                            set_float(&inputs, "Radius Top", 0.0)?;
                            set_primitive_dimension(&inputs, "Radius Bottom", *radius)?;
                            set_primitive_dimension(&inputs, "Depth", *depth)?;
                            set_primitive_fill_type(&node)?;
                            let center_base =
                                nodes.call_method1("new", ("GeometryNodeTransform",))?;
                            link_socket(
                                py,
                                &links,
                                &node.getattr("outputs")?.get_item("Mesh")?.unbind(),
                                center_base
                                    .getattr("inputs")?
                                    .get_item("Geometry")?
                                    .unbind(),
                            )?;
                            set_cone_centering(&center_base.getattr("inputs")?, *depth)?;
                            outputs.insert(
                                node_key,
                                center_base
                                    .getattr("outputs")?
                                    .get_item("Geometry")?
                                    .unbind(),
                            );
                        }
                        Operation::Transform {
                            input,
                            translation,
                            rotation_xyz,
                            scale,
                        } => {
                            let node = nodes.call_method1("new", ("GeometryNodeTransform",))?;
                            link_socket(
                                py,
                                &links,
                                &outputs[input],
                                node.getattr("inputs")?.get_item("Geometry")?.unbind(),
                            )?;
                            set_vector(&node.getattr("inputs")?, "Translation", *translation)?;
                            set_vector(&node.getattr("inputs")?, "Rotation", *rotation_xyz)?;
                            set_vector(&node.getattr("inputs")?, "Scale", *scale)?;
                            outputs.insert(
                                node_key,
                                node.getattr("outputs")?.get_item("Geometry")?.unbind(),
                            );
                        }
                        Operation::Join { inputs } => {
                            let node = nodes.call_method1("new", ("GeometryNodeJoinGeometry",))?;
                            for input in inputs {
                                link_socket(
                                    py,
                                    &links,
                                    &outputs[input],
                                    node.getattr("inputs")?.get_item("Geometry")?.unbind(),
                                )?;
                            }
                            outputs.insert(
                                node_key,
                                node.getattr("outputs")?.get_item("Geometry")?.unbind(),
                            );
                        }
                        Operation::NoiseDisplace {
                            input,
                            amplitude,
                            frequency,
                            seed: operation_seed,
                        } => {
                            let node_seed = object_seed.derive(&node_key, *operation_seed);
                            let position =
                                nodes.call_method1("new", ("GeometryNodeInputPosition",))?;
                            let offset = nodes.call_method1("new", ("ShaderNodeVectorMath",))?;
                            offset.setattr("operation", "ADD")?;
                            offset
                                .getattr("inputs")?
                                .get_item(1)?
                                .setattr("default_value", seed_offset(node_seed))?;
                            link_socket(
                                py,
                                &links,
                                &position.getattr("outputs")?.get_item("Position")?.unbind(),
                                offset.getattr("inputs")?.get_item("Vector")?.unbind(),
                            )?;
                            let noise = nodes.call_method1("new", ("ShaderNodeTexNoise",))?;
                            set_float(&noise.getattr("inputs")?, "Scale", *frequency)?;
                            link_socket(
                                py,
                                &links,
                                &offset.getattr("outputs")?.get_item("Vector")?.unbind(),
                                noise.getattr("inputs")?.get_item("Vector")?.unbind(),
                            )?;
                            let centered = nodes.call_method1("new", ("ShaderNodeMath",))?;
                            centered.setattr("operation", "SUBTRACT")?;
                            link_socket(
                                py,
                                &links,
                                &noise.getattr("outputs")?.get_item("Fac")?.unbind(),
                                centered.getattr("inputs")?.get_item(0)?.unbind(),
                            )?;
                            centered
                                .getattr("inputs")?
                                .get_item(1)?
                                .setattr("default_value", 0.5)?;
                            let doubled = nodes.call_method1("new", ("ShaderNodeMath",))?;
                            doubled.setattr("operation", "MULTIPLY")?;
                            link_socket(
                                py,
                                &links,
                                &centered.getattr("outputs")?.get_item("Value")?.unbind(),
                                doubled.getattr("inputs")?.get_item(0)?.unbind(),
                            )?;
                            doubled
                                .getattr("inputs")?
                                .get_item(1)?
                                .setattr("default_value", 2.0)?;
                            let amplitude_node = nodes.call_method1("new", ("ShaderNodeMath",))?;
                            amplitude_node.setattr("operation", "MULTIPLY")?;
                            link_socket(
                                py,
                                &links,
                                &doubled.getattr("outputs")?.get_item("Value")?.unbind(),
                                amplitude_node.getattr("inputs")?.get_item(0)?.unbind(),
                            )?;
                            amplitude_node
                                .getattr("inputs")?
                                .get_item(1)?
                                .setattr("default_value", *amplitude)?;
                            let normal = nodes.call_method1("new", ("GeometryNodeInputNormal",))?;
                            let scaled_normal =
                                nodes.call_method1("new", ("ShaderNodeVectorMath",))?;
                            scaled_normal.setattr("operation", "SCALE")?;
                            link_socket(
                                py,
                                &links,
                                &normal.getattr("outputs")?.get_item("Normal")?.unbind(),
                                scaled_normal
                                    .getattr("inputs")?
                                    .get_item("Vector")?
                                    .unbind(),
                            )?;
                            link_socket(
                                py,
                                &links,
                                &amplitude_node
                                    .getattr("outputs")?
                                    .get_item("Value")?
                                    .unbind(),
                                scaled_normal.getattr("inputs")?.get_item("Scale")?.unbind(),
                            )?;
                            let node = nodes.call_method1("new", ("GeometryNodeSetPosition",))?;
                            link_socket(
                                py,
                                &links,
                                &outputs[input],
                                node.getattr("inputs")?.get_item("Geometry")?.unbind(),
                            )?;
                            link_socket(
                                py,
                                &links,
                                &scaled_normal
                                    .getattr("outputs")?
                                    .get_item("Vector")?
                                    .unbind(),
                                node.getattr("inputs")?.get_item("Offset")?.unbind(),
                            )?;
                            outputs.insert(
                                node_key,
                                node.getattr("outputs")?.get_item("Geometry")?.unbind(),
                            );
                        }
                        _ => {
                            return Err(pyo3::exceptions::PyValueError::new_err(format!(
                                "unsupported Blender graph operation: {op:?}"
                            ))
                            .into());
                        }
                    }
                }
                let out = outputs.get(&graph.output).ok_or_else(|| {
                    pyo3::exceptions::PyValueError::new_err("graph output has no geometry socket")
                })?;
                let final_output = if let Some(material) = material {
                    let blender_material =
                        make_material(py, &bpy, &format!("SimForgeMaterial_{name}"), material)?;
                    obj.getattr("data")?
                        .getattr("materials")?
                        .call_method1("append", (&blender_material,))?;
                    let set_material = nodes.call_method1("new", ("GeometryNodeSetMaterial",))?;
                    link_socket(
                        py,
                        &links,
                        out,
                        set_material
                            .getattr("inputs")?
                            .get_item("Geometry")?
                            .unbind(),
                    )?;
                    set_material
                        .getattr("inputs")?
                        .get_item("Material")?
                        .setattr("default_value", &blender_material)?;
                    set_material
                        .getattr("outputs")?
                        .get_item("Geometry")?
                        .unbind()
                } else {
                    out.clone_ref(py)
                };
                link_socket(
                    py,
                    &links,
                    &final_output,
                    group_out.getattr("inputs")?.get_item("Geometry")?.unbind(),
                )?;
                let modifier = obj
                    .getattr("modifiers")?
                    .call_method1("new", ("SimForgeGeometry", "NODES"))?;
                modifier.setattr("node_group", tree_py)?;
                set_object_transform(&obj, transform)?;
                let _ = group_in;
                Ok(())
            })
            .map_err(backend)
    }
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
        return Err(pyo3::exceptions::PyValueError::new_err(format!(
            "Blender primitive socket {name:?} retained {actual} segments, requested {value}"
        )));
    }
    Ok(())
}

fn set_primitive_fill_type(node: &Bound<'_, PyAny>) -> PyResult<()> {
    node.setattr("fill_type", "TRIANGLE_FAN")?;
    let actual = node.getattr("fill_type")?.extract::<String>()?;
    if actual != "TRIANGLE_FAN" {
        return Err(pyo3::exceptions::PyValueError::new_err(format!(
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
        return Err(pyo3::exceptions::PyValueError::new_err(format!(
            "Blender primitive dimension {name:?} must be a positive finite float32; requested {value}"
        )));
    }
    let socket = inputs.get_item(name)?;
    socket.setattr("default_value", value)?;
    let actual = socket.getattr("default_value")?.extract::<f32>()?;
    if actual != expected {
        return Err(pyo3::exceptions::PyValueError::new_err(format!(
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
        return Err(pyo3::exceptions::PyValueError::new_err(format!(
            "Blender cone half-depth must be a nonzero finite float32; requested depth {depth}"
        )));
    }
    let expected = [0.0_f32, 0.0, -half_depth];
    let socket = inputs.get_item("Translation")?;
    socket.setattr("default_value", [0.0, 0.0, f64::from(-half_depth)])?;
    let actual = socket.getattr("default_value")?.extract::<[f32; 3]>()?;
    if actual != expected {
        return Err(pyo3::exceptions::PyValueError::new_err(format!(
            "Blender cone centering translation retained {actual:?}, expected float32 value {expected:?}"
        )));
    }
    Ok(())
}

fn seed_offset(seed: Seed) -> [f64; 3] {
    std::array::from_fn(|axis| seed.unit_f64("blender-noise-coordinate", axis as u64) * 1000.0)
}
// Keep the owned unbound socket handle alive through Blender's link creation call.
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
