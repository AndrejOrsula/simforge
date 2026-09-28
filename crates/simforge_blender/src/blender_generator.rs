use crate::{bake, dependencies, resources};

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use blr::blr_sys::PyObjectBase;
use blr::error::BlError;
use blr::export::{BlendExport, ObjExporter, UsdExporter};
use blr::pyo3;
use blr::pyo3::prelude::*;
use blr::pyo3::types::{PyDict, PyList};
use blr::types::nodes::{NodeTreeExt, NodeTreeInterfaceExt, NodeTreeNewExt};
use blr::types::{MeshCoordinateSpace, MeshSnapshotOptions, MeshSnapshotSource, Object, ObjectExt};
use blr::{BlendProject, BlenderSession, GeometryNodeTree};
use simforge_core::{
    AssetKind, AssetRecipe, Error, ExecutionModel, GenerationOutput, GenerationRequest, Generator,
    GeneratorDescriptor, GeometrySource, Material, Mesh, MeshObject, OutputFormat,
    ProducedArtifact, Result, Scene, Seed, Transform,
};
use simforge_graph::{Graph, GraphLimits, Operation};

/// Blender adapter. Construct and use on the same thread; BLR owns Blender's process runtime.
pub struct BlenderGenerator {
    session: BlenderSession,
    runtime_version: String,
}

impl std::fmt::Debug for BlenderGenerator {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("BlenderGenerator")
            .field("runtime_version", &self.runtime_version)
            .finish_non_exhaustive()
    }
}

impl BlenderGenerator {
    /// Initializes the process-lifetime Blender runtime on the current thread.
    ///
    /// This compatibility constructor delegates to [`BlenderGenerator::try_new`].
    ///
    /// # Errors
    ///
    /// Returns an error if the Blender runtime cannot be attached or queried.
    pub fn new() -> Result<Self> {
        Self::try_new()
    }

    /// Initializes the process-lifetime Blender runtime on the current thread.
    ///
    /// # Errors
    ///
    /// Returns an error if the Blender runtime cannot be attached or queried.
    pub fn try_new() -> Result<Self> {
        Python::initialize();
        let session = Python::attach(BlenderSession::from_attached).map_err(backend)?;
        disable_scripts_auto_execute(&session)?;
        let runtime_version = blender_version(&session)?;
        Ok(Self {
            session,
            runtime_version,
        })
    }

    // Keep Blender setup, generation, export, and cleanup in their existing order.
    #[allow(clippy::too_many_lines)]
    fn generate_inner(&self, request: &GenerationRequest<'_>) -> Result<GenerationOutput> {
        request.cancellation.check()?;
        disable_scripts_auto_execute(&self.session)?;
        request.recipe.validate(request.limits)?;
        validate_blender_recipe(request.recipe)?;
        for format in request.formats {
            extension(*format)?;
        }
        if !matches!(
            request.recipe.kind,
            AssetKind::Geometry | AssetKind::Model | AssetKind::Scene
        ) {
            return Err(Error::Unsupported(format!(
                "BlenderGenerator does not generate {:?} assets",
                request.recipe.kind
            )));
        }
        if request.recipe.generator != "blender" {
            return Err(Error::InvalidRecipe(format!(
                "BlenderGenerator cannot generate recipe for {:?}",
                request.recipe.generator
            )));
        }
        request
            .recipe
            .validate_extensions(&["blender:operations".into(), "blender:bake".into()])?;
        resources::validate(request.recipe)?;
        let bake_spec = bake::parse_bake(request.recipe)?;
        fs::create_dir_all(request.output_dir)?;

        let project = BlendProject::empty(&self.session).map_err(backend)?;
        let operation = (|| {
            for spec in &request.recipe.objects {
                request.cancellation.check()?;
                match &spec.geometry {
                    GeometrySource::Graph { graph } => {
                        graph.validate(&request.limits.graph)?;
                        let material = spec
                            .material
                            .as_deref()
                            .and_then(|id| request.recipe.materials.get(id).copied());
                        self.add_geometry_nodes(
                            &spec.name,
                            graph,
                            spec.transform,
                            &request.limits.graph,
                            request.seed.derive(&spec.name, 0),
                            material,
                        )?;
                    }
                    GeometrySource::Mesh { mesh } => {
                        mesh.validate()?;
                        self.add_mesh(&spec.name, mesh, spec.transform)?;
                        self.apply_material(
                            &spec.name,
                            spec.material
                                .as_deref()
                                .and_then(|id| request.recipe.materials.get(id).copied()),
                        )?;
                    }
                    GeometrySource::Import { path } => {
                        if !path.is_file() {
                            return Err(Error::InvalidRecipe(format!(
                                "import path is not a file: {}",
                                path.display()
                            )));
                        }
                        let before = self.object_names()?;
                        disable_scripts_auto_execute(&self.session)?;
                        project.import_default(path).map_err(backend)?;
                        self.configure_imported(
                            &before,
                            &spec.name,
                            spec.transform,
                            spec.material
                                .as_deref()
                                .and_then(|id| request.recipe.materials.get(id).copied()),
                        )?;
                    }
                    _ => {
                        return Err(Error::Unsupported(format!(
                            "BlenderGenerator does not support geometry source {:?}",
                            spec.geometry
                        )));
                    }
                }
            }

            resources::apply(&self.session, &project, request.recipe, request.seed)?;
            request.cancellation.check()?;
            let baked = if let Some(spec) = &bake_spec {
                bake::apply(&self.session, request, spec)?
            } else {
                bake::BakeOutput {
                    artifacts: Vec::new(),
                    metadata: BTreeMap::new(),
                }
            };

            let mut metadata = BTreeMap::new();
            metadata.insert("blender_version".into(), self.runtime_version.clone());
            metadata.insert("blr_version".into(), "0.2.0".into());
            metadata.extend(baked.metadata);
            let scene = self.snapshot()?;
            let metrics = scene.validate()?;
            if metrics.objects > request.limits.max_objects
                || metrics.vertices > request.limits.max_vertices
                || metrics.triangles > request.limits.max_triangles
            {
                return Err(Error::InvalidRecipe(
                    "evaluated Blender geometry exceeds generation limits".into(),
                ));
            }
            let mut artifacts = baked.artifacts;
            let mut artifact_paths: BTreeSet<PathBuf> = artifacts
                .iter()
                .map(|artifact| artifact.path.clone())
                .collect();
            for format in request.formats {
                request.cancellation.check()?;
                if *format == OutputFormat::Sdf {
                    let meshes = request.output_dir.join("meshes");
                    fs::create_dir_all(&meshes)?;
                    let before = files_under(request.output_dir)?;
                    let glb = meshes.join("model.glb");
                    project.export_default(&glb).map_err(backend)?;
                    if !glb.is_file() || fs::metadata(&glb)?.len() == 0 {
                        return Err(Error::Backend("Blender failed to export SDF mesh".into()));
                    }
                    let current_bytes = files_under(request.output_dir)?.iter().try_fold(
                        0_u64,
                        |total, path| {
                            total
                                .checked_add(fs::metadata(request.output_dir.join(path))?.len())
                                .ok_or_else(|| {
                                    Error::InvalidRecipe("SDF artifact byte count overflow".into())
                                })
                        },
                    )?;
                    let options = simforge_format::ExportOptions {
                        max_bytes: request
                            .limits
                            .max_artifact_bytes
                            .saturating_sub(current_bytes),
                        cancellation: request.cancellation.clone(),
                    };
                    let exported = simforge_format::write_sdf_metadata(
                        request.output_dir,
                        &request.recipe.name,
                        "meshes/model.glb",
                        &options,
                    )?;
                    for path in files_under(request.output_dir)?.difference(&before) {
                        if artifact_paths.insert(path.clone()) {
                            artifacts.push(ProducedArtifact::new(path.clone(), OutputFormat::Sdf));
                        }
                    }
                    for artifact in exported {
                        if artifact_paths.insert(artifact.path.clone()) {
                            artifacts.push(artifact);
                        }
                    }
                    continue;
                }
                if matches!(*format, OutputFormat::Ply | OutputFormat::Stl) {
                    let current_bytes = files_under(request.output_dir)?.iter().try_fold(
                        0_u64,
                        |total, path| {
                            total
                                .checked_add(fs::metadata(request.output_dir.join(path))?.len())
                                .ok_or_else(|| {
                                    Error::InvalidRecipe("artifact byte count overflow".into())
                                })
                        },
                    )?;
                    let options = simforge_format::ExportOptions {
                        max_bytes: request
                            .limits
                            .max_artifact_bytes
                            .saturating_sub(current_bytes),
                        cancellation: request.cancellation.clone(),
                    };
                    let exported = simforge_format::export_scene_with_options(
                        &scene,
                        *format,
                        request.output_dir,
                        &request.recipe.name,
                        &options,
                    )?;
                    for artifact in exported {
                        if artifact_paths.insert(artifact.path.clone()) {
                            artifacts.push(artifact);
                        }
                    }
                    continue;
                }
                let path = request.output_dir.join(format!(
                    "{}.{}",
                    safe_stem(&request.recipe.name),
                    extension(*format)?
                ));
                let before = files_under(request.output_dir)?;
                match format {
                    OutputFormat::Blend => project.save(&path).map_err(backend)?,
                    OutputFormat::Obj => self
                        .session
                        .with_python(|access| {
                            ObjExporter::builder()
                                .apply_transform(true)
                                .build()?
                                .export(access, &path)
                        })
                        .map_err(backend)?,
                    OutputFormat::Usd
                    | OutputFormat::Usda
                    | OutputFormat::Usdc
                    | OutputFormat::Usdz => self
                        .session
                        .with_python(|access| {
                            UsdExporter::builder()
                                .root_prim_path("/Asset")
                                .build()?
                                .export(access, &path)
                        })
                        .map_err(backend)?,
                    OutputFormat::Glb
                    | OutputFormat::Gltf
                    | OutputFormat::Abc
                    | OutputFormat::Fbx => project.export_default(&path).map_err(backend)?,
                    _ => {
                        return Err(Error::Unsupported(format!(
                            "BlenderGenerator does not support output format {format:?}"
                        )));
                    }
                };
                if !path.is_file() || fs::metadata(&path)?.len() == 0 {
                    return Err(Error::Backend(format!(
                        "Blender export did not produce a nonempty file: {}",
                        path.display()
                    )));
                }
                for output in files_under(request.output_dir)?.difference(&before) {
                    if artifact_paths.insert(output.clone()) {
                        artifacts.push(ProducedArtifact::new(output.clone(), *format));
                    }
                }
            }
            let mut total_artifact_bytes = 0_u64;
            for artifact in &artifacts {
                let artifact_path = request.output_dir.join(&artifact.path);
                let bytes = fs::metadata(&artifact_path)?.len();
                if bytes > request.limits.max_artifact_bytes {
                    return Err(Error::InvalidRecipe(format!(
                        "artifact {} exceeds byte limit",
                        artifact.path.display()
                    )));
                }
                total_artifact_bytes = total_artifact_bytes
                    .checked_add(bytes)
                    .ok_or_else(|| Error::InvalidRecipe("artifact byte count overflow".into()))?;
            }
            if total_artifact_bytes > request.limits.max_artifact_bytes {
                return Err(Error::InvalidRecipe(
                    "total artifact bytes exceed generation limit".into(),
                ));
            }
            let mut output = GenerationOutput::new(artifacts, metrics);
            output.metadata = metadata;
            Ok(output)
        })();
        if operation.is_err() {
            // Reloading an empty project removes partial scene state. BLR never finalizes Python in-process.
            let _ = BlendProject::empty(&self.session);
        }
        operation
    }

    fn add_mesh(&self, name: &str, mesh: &Mesh, transform: Transform) -> Result<()> {
        self.session
            .with_python(|access| {
                let py = access.raw_python();
                let bpy = py.import("bpy")?;
                let data = bpy.getattr("data")?;
                let mesh_data = data.getattr("meshes")?.call_method1("new", (name,))?;
                let vertices = PyList::new(py, mesh.positions.iter().map(|p| p.to_vec()))?;
                let faces = PyList::new(py, mesh.triangles.iter().map(|p| p.to_vec()))?;
                mesh_data.call_method1("from_pydata", (vertices, PyList::empty(py), faces))?;
                mesh_data.call_method0("update")?;
                if !mesh.uvs.is_empty() && !mesh.triangles.is_empty() {
                    let uv_kwargs = PyDict::new(py);
                    uv_kwargs.set_item("name", "UVMap")?;
                    let uv_layer =
                        mesh_data
                            .getattr("uv_layers")?
                            .call_method("new", (), Some(&uv_kwargs))?;
                    let uv_values = PyList::new(
                        py,
                        mesh.triangles
                            .iter()
                            .flatten()
                            .flat_map(|index| mesh.uvs[*index as usize].into_iter()),
                    )?;
                    uv_layer
                        .getattr("data")?
                        .call_method1("foreach_set", ("uv", uv_values))?;
                }
                if !mesh.normals.is_empty() && !mesh.triangles.is_empty() {
                    let corner_normals = PyList::new(
                        py,
                        mesh.triangles.iter().flat_map(|triangle| {
                            triangle.iter().map(|index| mesh.normals[*index as usize])
                        }),
                    )?;
                    mesh_data.call_method1("normals_split_custom_set", (corner_normals,))?;
                }
                let object = data
                    .getattr("objects")?
                    .call_method1("new", (name, mesh_data))?;
                bpy.getattr("context")?
                    .getattr("collection")?
                    .getattr("objects")?
                    .call_method1("link", (&object,))?;
                set_object_transform(&object, transform)?;
                Ok(())
            })
            .map_err(backend)
    }

    // Node construction order is significant to Blender's graph evaluation.
    #[allow(clippy::too_many_lines)]
    fn add_geometry_nodes(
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

    fn snapshot(&self) -> Result<Scene> {
        self.session
            .with_python(|access| {
                let py = access.raw_python();
                let bpy = py.import("bpy")?;
                let objects = bpy
                    .getattr("context")?
                    .getattr("scene")?
                    .getattr("objects")?;
                let depsgraph = blr::bpy::evaluated_depsgraph_get(py)?;
                let mut result = Vec::new();
                for object in objects.try_iter()? {
                    let object = object?;
                    if object.getattr("type")?.extract::<String>()? != "MESH" {
                        continue;
                    }
                    let name = object.getattr("name")?.extract::<String>()?;
                    let object_handle = Object::from_name(access, &name)?;
                    let snapshot = object_handle.mesh_snapshot(
                        access,
                        MeshSnapshotSource::Evaluated(&depsgraph),
                        MeshCoordinateSpace::World,
                        &MeshSnapshotOptions::default(),
                    )?;
                    let mirrored = snapshot.mirrored;
                    let mesh = Mesh::new(
                        snapshot
                            .positions
                            .into_iter()
                            .map(|p| p.map(f64::from))
                            .collect(),
                        // A reflection changes handedness. Static writers consume the baked world
                        // snapshot, so invert its winding to keep outward-facing surfaces.
                        snapshot
                            .triangles
                            .into_iter()
                            .map(|mut triangle| {
                                if mirrored {
                                    triangle.swap(1, 2);
                                }
                                triangle
                            })
                            .collect(),
                    );
                    let material = object.getattr("active_material").ok().and_then(|value| {
                        if value.is_none() {
                            None
                        } else {
                            read_material(&value).ok()
                        }
                    });
                    let mut mesh_object = MeshObject::new(name, mesh);
                    mesh_object.material = material;
                    result.push(mesh_object);
                }
                Ok(Scene { objects: result })
            })
            .map_err(backend)
    }

    fn apply_material(&self, object_name: &str, material: Option<Material>) -> Result<()> {
        let Some(material) = material else {
            return Ok(());
        };
        self.session
            .with_python(|access| {
                let py = access.raw_python();
                let bpy = py.import("bpy")?;
                let object = bpy
                    .getattr("data")?
                    .getattr("objects")?
                    .get_item(object_name)?;
                assign_material(py, &bpy, &object, material)?;
                Ok(())
            })
            .map_err(backend)
    }

    fn object_names(&self) -> Result<BTreeSet<String>> {
        self.session
            .with_python(|access| {
                let bpy = access.raw_python().import("bpy")?;
                let objects = bpy
                    .getattr("context")?
                    .getattr("scene")?
                    .getattr("objects")?;
                let mut names = BTreeSet::new();
                for object in objects.try_iter()? {
                    names.insert(object?.getattr("name")?.extract::<String>()?);
                }
                Ok(names)
            })
            .map_err(backend)
    }

    // Imported objects must be classified and configured in one Blender session operation.
    #[allow(clippy::too_many_lines)]
    fn configure_imported(
        &self,
        before: &BTreeSet<String>,
        name: &str,
        transform: Transform,
        material: Option<Material>,
    ) -> Result<()> {
        self.session
            .with_python(|access| {
                let py = access.raw_python();
                let bpy = py.import("bpy")?;
                let objects = bpy
                    .getattr("context")?
                    .getattr("scene")?
                    .getattr("objects")?;
                let mut imported = Vec::new();
                for object in objects.try_iter()? {
                    let object = object?;
                    if !before.contains(&object.getattr("name")?.extract::<String>()?) {
                        imported.push(object);
                    }
                }
                if imported.is_empty() {
                    return Err(BlError::ValueError(
                        "import completed without creating scene objects".into(),
                    ));
                }
                let mut meshes = Vec::new();
                let mut empties = Vec::new();
                for object in &imported {
                    match object.getattr("type")?.extract::<String>()?.as_str() {
                        "MESH" => meshes.push(object),
                        "EMPTY" => empties.push(object),
                        other => {
                            return Err(BlError::ValueError(format!(
                                "static import does not support Blender object type {other:?}"
                            )));
                        }
                    }
                }
                let Some(initial_active) = meshes.first() else {
                    return Err(BlError::ValueError(
                        "static import completed without mesh objects".into(),
                    ));
                };
                for object in objects.try_iter()? {
                    object?.call_method1("select_set", (false,))?;
                }
                for object in &meshes {
                    object.call_method1("select_set", (true,))?;
                }
                bpy.getattr("context")?
                    .getattr("view_layer")?
                    .getattr("objects")?
                    .setattr("active", initial_active)?;
                let mesh_names = meshes
                    .iter()
                    .map(|object| object.getattr("name")?.extract::<String>())
                    .collect::<PyResult<Vec<_>>>()?;
                let convert_kwargs = PyDict::new(py);
                convert_kwargs.set_item("target", "MESH")?;
                bpy.getattr("ops")?
                    .getattr("object")?
                    .getattr("convert")?
                    .call((), Some(&convert_kwargs))?;
                let data_objects = bpy.getattr("data")?.getattr("objects")?;
                let mut converted_meshes = Vec::new();
                for mesh_name in mesh_names {
                    let object = data_objects.call_method1("get", (mesh_name,))?;
                    if object.is_none() {
                        return Err(BlError::ValueError(
                            "Blender conversion removed an imported mesh object".into(),
                        ));
                    }
                    object.call_method1("select_set", (true,))?;
                    converted_meshes.push(object);
                }
                let Some(active) = converted_meshes.first() else {
                    return Err(BlError::ValueError(
                        "Blender conversion removed every imported mesh object".into(),
                    ));
                };
                bpy.getattr("context")?
                    .getattr("view_layer")?
                    .getattr("objects")?
                    .setattr("active", active)?;
                if converted_meshes.len() > 1 {
                    bpy.getattr("ops")?
                        .getattr("object")?
                        .getattr("join")?
                        .call0()?;
                }

                let world = active.getattr("matrix_world")?.call_method0("copy")?;
                active.setattr("parent", py.None())?;
                active.setattr("matrix_world", &world)?;
                let kwargs = PyDict::new(py);
                kwargs.set_item("location", true)?;
                kwargs.set_item("rotation", true)?;
                kwargs.set_item("scale", true)?;
                bpy.getattr("ops")?
                    .getattr("object")?
                    .getattr("transform_apply")?
                    .call((), Some(&kwargs))?;

                let remove_kwargs = PyDict::new(py);
                remove_kwargs.set_item("do_unlink", true)?;
                for object in &empties {
                    bpy.getattr("data")?.getattr("objects")?.call_method(
                        "remove",
                        (object,),
                        Some(&remove_kwargs),
                    )?;
                }
                active.setattr("name", name)?;
                if let Some(material) = material {
                    assign_material(py, &bpy, active, material)?;
                }
                set_object_transform(active, transform)?;
                Ok(())
            })
            .map_err(backend)
    }
}

impl Generator for BlenderGenerator {
    fn descriptor(&self) -> GeneratorDescriptor {
        GeneratorDescriptor::new(
            "blender",
            format!(
                "{}+blr-{}+simforge-{}",
                self.runtime_version,
                "0.2.0",
                env!("CARGO_PKG_VERSION")
            ),
            vec![
                OutputFormat::Blend,
                OutputFormat::Glb,
                OutputFormat::Gltf,
                OutputFormat::Obj,
                OutputFormat::Ply,
                OutputFormat::Stl,
                OutputFormat::Abc,
                OutputFormat::Fbx,
                OutputFormat::Usd,
                OutputFormat::Usda,
                OutputFormat::Usdc,
                OutputFormat::Usdz,
                OutputFormat::Sdf,
            ],
            ExecutionModel::InProcess,
        )
    }

    fn generate(&self, request: &GenerationRequest<'_>) -> Result<GenerationOutput> {
        self.generate_inner(request)
    }

    fn input_files(&self, recipe: &AssetRecipe) -> Result<Vec<PathBuf>> {
        validate_blender_recipe(recipe)?;
        let mut files = dependencies::input_files(&self.session, recipe)?;
        files.sort();
        files.dedup();
        Ok(files)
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

fn set_object_transform(object: &Bound<'_, PyAny>, transform: Transform) -> PyResult<()> {
    object.setattr("location", transform.translation)?;
    object.setattr("rotation_euler", transform.rotation_xyz)?;
    object.setattr("scale", transform.scale)
}

fn assign_material(
    py: Python<'_>,
    bpy: &Bound<'_, PyAny>,
    object: &Bound<'_, PyAny>,
    material: Material,
) -> PyResult<()> {
    let slots = object.getattr("data")?.getattr("materials")?;
    slots.call_method0("clear")?;
    let name = format!(
        "SimForgeMaterial_{}",
        object.getattr("name")?.extract::<String>()?
    );
    let mat = make_material(py, bpy, &name, material)?;
    slots.call_method1("append", (&mat,))?;
    Ok(())
}

fn make_material<'py>(
    py: Python<'py>,
    bpy: &Bound<'py, PyAny>,
    name: &str,
    material: Material,
) -> PyResult<Bound<'py, PyAny>> {
    let mat = bpy
        .getattr("data")?
        .getattr("materials")?
        .call_method1("new", (name,))?;
    mat.setattr("diffuse_color", material.base_color)?;
    mat.setattr("use_nodes", true)?;
    let node = mat
        .getattr("node_tree")?
        .getattr("nodes")?
        .get_item("Principled BSDF")?;
    let inputs = node.getattr("inputs")?;
    inputs
        .get_item("Base Color")?
        .setattr("default_value", material.base_color)?;
    inputs
        .get_item("Alpha")?
        .setattr("default_value", material.base_color[3])?;
    inputs
        .get_item("Metallic")?
        .setattr("default_value", material.metallic)?;
    inputs
        .get_item("Roughness")?
        .setattr("default_value", material.roughness)?;
    let _ = py;
    Ok(mat)
}

fn read_material(material: &Bound<'_, PyAny>) -> PyResult<Material> {
    let node = material
        .getattr("node_tree")?
        .getattr("nodes")?
        .get_item("Principled BSDF")?;
    let inputs = node.getattr("inputs")?;
    Ok(Material {
        base_color: inputs
            .get_item("Base Color")?
            .getattr("default_value")?
            .extract()?,
        metallic: inputs
            .get_item("Metallic")?
            .getattr("default_value")?
            .extract()?,
        roughness: inputs
            .get_item("Roughness")?
            .getattr("default_value")?
            .extract()?,
    })
}

fn blender_version(session: &BlenderSession) -> Result<String> {
    session
        .with_python(|access| {
            let app = access.raw_python().import("bpy")?.getattr("app")?;
            let (major, minor, patch) = app.getattr("version")?.extract::<(u32, u32, u32)>()?;
            Ok(format!("{major}.{minor}.{patch}"))
        })
        .map_err(backend)
}

fn backend(error: impl std::fmt::Display) -> Error {
    Error::Backend(error.to_string())
}

pub(crate) fn disable_scripts_auto_execute(session: &BlenderSession) -> Result<()> {
    session
        .with_python(|access| {
            let bpy = access.raw_python().import("bpy")?;
            let filepaths = bpy
                .getattr("context")?
                .getattr("preferences")?
                .getattr("filepaths")?;
            filepaths.setattr("use_scripts_auto_execute", false)?;
            if filepaths
                .getattr("use_scripts_auto_execute")?
                .extract::<bool>()?
            {
                return Err(BlError::ValueError(
                    "Blender did not disable script auto-execution".into(),
                ));
            }
            Ok(())
        })
        .map_err(|error| {
            Error::Backend(format!(
                "failed to disable Blender script auto-execution: {error}"
            ))
        })
}

fn safe_stem(name: &str) -> String {
    let stem: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || "-_".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    if stem.is_empty() {
        "asset".into()
    } else {
        stem
    }
}

fn files_under(root: &std::path::Path) -> Result<BTreeSet<PathBuf>> {
    fn visit(
        root: &std::path::Path,
        directory: &std::path::Path,
        files: &mut BTreeSet<PathBuf>,
    ) -> Result<()> {
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                return Err(Error::Backend(format!(
                    "backend created symlink output: {}",
                    entry.path().display()
                )));
            }
            if kind.is_dir() {
                visit(root, &entry.path(), files)?;
            } else if kind.is_file() {
                let relative = entry
                    .path()
                    .strip_prefix(root)
                    .map_err(|e| Error::Backend(e.to_string()))?
                    .to_path_buf();
                files.insert(relative);
            }
        }
        Ok(())
    }
    let mut files = BTreeSet::new();
    visit(root, root, &mut files)?;
    Ok(files)
}

fn extension(format: OutputFormat) -> Result<&'static str> {
    Ok(match format {
        OutputFormat::Blend => "blend",
        OutputFormat::Glb => "glb",
        OutputFormat::Gltf => "gltf",
        OutputFormat::Obj => "obj",
        OutputFormat::Ply => "ply",
        OutputFormat::Stl => "stl",
        OutputFormat::Abc => "abc",
        OutputFormat::Fbx => "fbx",
        OutputFormat::Usd => "usd",
        OutputFormat::Usda => "usda",
        OutputFormat::Usdc => "usdc",
        OutputFormat::Usdz => "usdz",
        OutputFormat::Sdf => "sdf",
        _ => {
            return Err(Error::Unsupported(format!(
                "BlenderGenerator does not support output format {format:?}"
            )));
        }
    })
}

fn validate_blender_recipe(recipe: &AssetRecipe) -> Result<()> {
    for object in &recipe.objects {
        match &object.geometry {
            GeometrySource::Graph { graph } => {
                for operation in graph.nodes.values() {
                    match operation {
                        Operation::Cube { .. }
                        | Operation::Grid { .. }
                        | Operation::UvSphere { .. }
                        | Operation::Cylinder { .. }
                        | Operation::Cone { .. }
                        | Operation::Transform { .. }
                        | Operation::Join { .. }
                        | Operation::NoiseDisplace { .. } => {}
                        _ => {
                            return Err(Error::Unsupported(format!(
                                "BlenderGenerator does not support graph operation {operation:?}"
                            )));
                        }
                    }
                }
            }
            GeometrySource::Mesh { .. } | GeometrySource::Import { .. } => {}
            _ => {
                return Err(Error::Unsupported(format!(
                    "BlenderGenerator does not support geometry source {:?}",
                    object.geometry
                )));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blender_extensions_are_explicit_and_safe_stems_are_path_free() {
        assert_eq!(
            extension(OutputFormat::Usdz).expect("USDZ has a Blender extension"),
            "usdz"
        );
        assert_eq!(
            extension(OutputFormat::Sdf).expect("SDF has a Blender extension"),
            "sdf"
        );
        assert_eq!(safe_stem("../../a b"), "______a_b");
    }
}
