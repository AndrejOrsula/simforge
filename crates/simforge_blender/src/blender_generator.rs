use crate::{bake, dependencies, resources};

mod export;
mod geometry_nodes;
mod materials;
mod validation;

use export::{extension, normalize_zip_timestamps};
pub(crate) use materials::make_material;
use materials::{assign_material, read_material};
use validation::validate_blender_recipe;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use blr::error::BlError;
use blr::export::{BlendExport, ObjExporter, UsdExporter};
use blr::pyo3::prelude::*;
use blr::pyo3::types::{PyDict, PyList};
use blr::types::{MeshCoordinateSpace, MeshSnapshotOptions, MeshSnapshotSource, Object, ObjectExt};
use blr::{BlendProject, BlenderSession};
use simforge_core::{
    AssetKind, AssetRecipe, Error, ExecutionModel, GenerationOutput, GenerationRequest, Generator,
    GeneratorDescriptor, GeometrySource, Material, Mesh, MeshObject, OutputFormat,
    ProducedArtifact, Result, Scene, Transform,
};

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
        resources::validate_request_seed(request.recipe, request.seed)?;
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
                        let path = import_source(path)?;
                        let before = self.object_names()?;
                        disable_scripts_auto_execute(&self.session)?;
                        project.import_default(&path).map_err(backend)?;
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
                    self.with_export_meshes(|| project.export_default(&glb).map_err(backend))?;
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
                    OutputFormat::Obj => self.with_export_meshes(|| {
                        self.session
                            .with_python(|access| {
                                ObjExporter::builder()
                                    .apply_transform(true)
                                    .build()?
                                    .export(access, &path)
                            })
                            .map_err(backend)
                    })?,
                    OutputFormat::Usd
                    | OutputFormat::Usda
                    | OutputFormat::Usdc
                    | OutputFormat::Usdz => self.with_export_meshes(|| {
                        self.session
                            .with_python(|access| {
                                UsdExporter::builder()
                                    .root_prim_path("/Asset")
                                    .build()?
                                    .export(access, &path)
                            })
                            .map_err(backend)
                    })?,
                    OutputFormat::Glb
                    | OutputFormat::Gltf
                    | OutputFormat::Abc
                    | OutputFormat::Fbx => {
                        self.with_export_meshes(|| project.export_default(&path).map_err(backend))?
                    }
                    _ => {
                        return Err(Error::Unsupported(format!(
                            "BlenderGenerator does not support output format {format:?}"
                        )));
                    }
                };
                if *format == OutputFormat::Usdz && path.is_file() {
                    // Normalization reads the central directory, so the byte limit applies first.
                    if fs::metadata(&path)?.len() > request.limits.max_artifact_bytes {
                        return Err(Error::InvalidRecipe(format!(
                            "artifact {} exceeds byte limit",
                            path.display()
                        )));
                    }
                    normalize_zip_timestamps(&path)?;
                }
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

fn set_object_transform(object: &Bound<'_, PyAny>, transform: Transform) -> PyResult<()> {
    object.setattr("location", transform.translation)?;
    object.setattr("rotation_euler", transform.rotation_xyz)?;
    object.setattr("scale", transform.scale)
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

/// The path Blender imports for a recipe import: the canonical file discovery scanned, confined
/// and hashed, so the importer resolves relative references from the same directory.
fn import_source(path: &std::path::Path) -> Result<PathBuf> {
    if !path.is_file() {
        return Err(Error::InvalidRecipe(format!(
            "import path is not a file: {}",
            path.display()
        )));
    }
    dependencies::canonical_import(path)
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

    #[cfg(unix)]
    #[test]
    fn imports_resolve_to_the_canonical_path_discovery_scans() {
        // `assets/scene.gltf` links to `pack/scene.gltf`; Blender must import the pack file so
        // relative URIs resolve beside it, as discovery resolved, confined and hashed them.
        let dir = tempfile::tempdir().expect("temporary directory");
        let pack = dir.path().join("pack");
        let assets = dir.path().join("assets");
        fs::create_dir_all(&pack).expect("create pack directory");
        fs::create_dir_all(&assets).expect("create assets directory");
        let target = pack.join("scene.gltf");
        fs::write(
            &target,
            br#"{"buffers":[{"uri":"mesh.bin","byteLength":1}]}"#,
        )
        .expect("write glTF fixture");
        fs::write(pack.join("mesh.bin"), b"m").expect("write buffer fixture");
        let link = assets.join("scene.gltf");
        std::os::unix::fs::symlink(&target, &link).expect("create import symlink");

        let imported = import_source(&link).expect("symlinked import resolves");
        assert_eq!(
            imported,
            dependencies::canonical_import(&link).expect("discovery resolves the import")
        );
        assert_eq!(
            imported,
            fs::canonicalize(&target).expect("canonicalize target")
        );

        let missing = import_source(&assets.join("absent.gltf")).expect_err("missing import");
        assert!(
            matches!(&missing, Error::InvalidRecipe(message) if message.contains("import path is not a file")),
            "{missing}"
        );
    }
}
