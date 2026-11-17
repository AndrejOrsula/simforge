use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::{fmt, fs};

use super::{export, materials, validation};
use crate::bake::{BakeOutput, BakeSpec};
use crate::{bake, dependencies, resources};
use blr::error::BlError;
use blr::export::{BlendExport, ObjExporter, UsdExporter};
use blr::pyo3::prelude::*;
use blr::pyo3::types::{PyDict, PyList};
use blr::types::{
    Depsgraph, MeshCoordinateSpace, MeshSnapshot, MeshSnapshotOptions, MeshSnapshotSource, Object,
    ObjectExt,
};
use blr::{BlResult, BlendProject, BlenderSession, SessionAccess, bpy};
use simforge_core::{
    AssetKind, AssetRecipe, Error, ExecutionModel, GenerationLimits, GenerationOutput,
    GenerationRequest, Generator, GeneratorDescriptor, GeometrySource, GeometryStats, Material,
    Mesh, MeshObject, ObjectSpec, OutputFormat, ProducedArtifact, Result, Scene, Transform,
};
use simforge_format::ExportOptions;

/// Blender adapter. Construct and use on the same thread; BLR owns Blender's process runtime.
pub struct BlenderGenerator {
    pub(super) session: BlenderSession,
    runtime_version: String,
}

impl fmt::Debug for BlenderGenerator {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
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
    fn generate_inner(&self, request: &GenerationRequest<'_>) -> Result<GenerationOutput> {
        request.cancellation.check()?;
        disable_scripts_auto_execute(&self.session)?;
        validate_recipe_capabilities(request)?;
        let bake_spec = prepare_blender_extensions(request)?;
        fs::create_dir_all(request.output_dir)?;

        let project = BlendProject::empty(&self.session).map_err(backend)?;
        let operation = self.generate_project(&project, request, bake_spec.as_ref());
        if operation.is_err() {
            // Reloading an empty project removes partial scene state. BLR never finalizes Python in-process.
            let _ = BlendProject::empty(&self.session);
        }
        operation
    }

    /// Populates, evaluates, bakes, snapshots, and exports a fresh Blender project.
    fn generate_project(
        &self,
        project: &BlendProject,
        request: &GenerationRequest<'_>,
        bake_spec: Option<&BakeSpec>,
    ) -> Result<GenerationOutput> {
        self.populate_project_objects(project, request)?;
        resources::apply(&self.session, project, request.recipe, request.seed)?;
        request.cancellation.check()?;
        let baked = run_bake_stage(&self.session, request, bake_spec)?;
        let metadata = build_generation_metadata(&self.runtime_version, baked.metadata);
        let scene = self.snapshot()?;
        let metrics = scene.validate()?;
        validate_scene_metrics(&metrics, request.limits)?;
        let artifacts = self.export_requested_formats(project, request, &scene, baked.artifacts)?;
        validate_artifact_byte_limits(
            request.output_dir,
            &artifacts,
            request.limits.max_artifact_bytes,
        )?;
        let mut output = GenerationOutput::new(artifacts, metrics);
        output.metadata = metadata;
        Ok(output)
    }

    /// Evaluates and inserts each recipe object into the active Blender scene.
    fn populate_project_objects(
        &self,
        project: &BlendProject,
        request: &GenerationRequest<'_>,
    ) -> Result<()> {
        for spec in &request.recipe.objects {
            request.cancellation.check()?;
            self.add_recipe_object(project, request, spec)?;
        }
        Ok(())
    }

    /// Adds one recipe object to the Blender project according to its geometry source.
    fn add_recipe_object(
        &self,
        project: &BlendProject,
        request: &GenerationRequest<'_>,
        spec: &ObjectSpec,
    ) -> Result<()> {
        match &spec.geometry {
            GeometrySource::Graph { graph } => {
                graph.validate(&request.limits.graph)?;
                let material = recipe_material(request.recipe, spec.material.as_deref());
                self.add_geometry_nodes(
                    &spec.name,
                    graph,
                    spec.transform,
                    &request.limits.graph,
                    request.seed.derive(&spec.name, 0),
                    material,
                )
            }
            GeometrySource::Mesh { mesh } => {
                mesh.validate()?;
                self.add_mesh(&spec.name, mesh, spec.transform)?;
                let material = recipe_material(request.recipe, spec.material.as_deref());
                self.apply_material(&spec.name, material)
            }
            GeometrySource::Import { path } => {
                self.import_recipe_object(project, request.recipe, spec, path)
            }
            _ => Err(Error::Unsupported(format!(
                "BlenderGenerator does not support geometry source {:?}",
                spec.geometry
            ))),
        }
    }

    /// Imports an external asset file into the Blender scene and configures it as one object.
    fn import_recipe_object(
        &self,
        project: &BlendProject,
        recipe: &AssetRecipe,
        spec: &ObjectSpec,
        path: &Path,
    ) -> Result<()> {
        let path = import_source(path)?;
        let before = self.object_names()?;
        disable_scripts_auto_execute(&self.session)?;
        project.import_default(&path).map_err(backend)?;
        self.configure_imported(
            &before,
            &spec.name,
            spec.transform,
            recipe_material(recipe, spec.material.as_deref()),
        )
    }

    /// Exports all requested formats and returns the deduplicated artifact list.
    fn export_requested_formats(
        &self,
        project: &BlendProject,
        request: &GenerationRequest<'_>,
        scene: &Scene,
        artifacts: Vec<ProducedArtifact>,
    ) -> Result<Vec<ProducedArtifact>> {
        let mut collector = ArtifactCollector::new(artifacts);
        for format in request.formats {
            request.cancellation.check()?;
            match *format {
                OutputFormat::Sdf => {
                    self.export_sdf_format(project, request, &mut collector)?;
                }
                OutputFormat::Ply | OutputFormat::Stl => {
                    export_native_scene_format(scene, *format, request, &mut collector)?;
                }
                _ => {
                    self.export_blender_format(project, *format, request, &mut collector)?;
                }
            }
        }
        Ok(collector.artifacts)
    }

    /// Exports a Blender GLB mesh and writes SDF metadata files around it.
    fn export_sdf_format(
        &self,
        project: &BlendProject,
        request: &GenerationRequest<'_>,
        collector: &mut ArtifactCollector,
    ) -> Result<()> {
        let meshes = request.output_dir.join("meshes");
        fs::create_dir_all(&meshes)?;
        let before = files_under(request.output_dir)?;
        let glb = meshes.join("model.glb");
        self.with_export_meshes(|| project.export_default(&glb).map_err(backend))?;
        if !glb.is_file() || fs::metadata(&glb)?.len() == 0 {
            return Err(Error::Backend("Blender failed to export SDF mesh".into()));
        }
        let options = remaining_export_options(request, "SDF artifact byte count overflow")?;
        let exported = simforge_format::write_sdf_metadata(
            request.output_dir,
            &request.recipe.name,
            "meshes/model.glb",
            &options,
        )?;
        collector.push_new_in_dir(request.output_dir, &before, OutputFormat::Sdf)?;
        collector.push_unique(exported);
        Ok(())
    }

    /// Exports one Blender-backed format, normalizes USDZ timestamps, and records created files.
    fn export_blender_format(
        &self,
        project: &BlendProject,
        format: OutputFormat,
        request: &GenerationRequest<'_>,
        collector: &mut ArtifactCollector,
    ) -> Result<()> {
        let path = request.output_dir.join(format!(
            "{}.{}",
            safe_stem(&request.recipe.name),
            export::extension(format)?
        ));
        let before = files_under(request.output_dir)?;
        self.run_blender_exporter(project, format, &path)?;
        if format == OutputFormat::Usdz && path.is_file() {
            finalize_usdz_export(&path, request.limits.max_artifact_bytes)?;
        }
        if !path.is_file() || fs::metadata(&path)?.len() == 0 {
            return Err(Error::Backend(format!(
                "Blender export did not produce a nonempty file: {}",
                path.display()
            )));
        }
        collector.push_new_in_dir(request.output_dir, &before, format)
    }

    /// Invokes the Blender exporter corresponding to `format`.
    fn run_blender_exporter(
        &self,
        project: &BlendProject,
        format: OutputFormat,
        path: &Path,
    ) -> Result<()> {
        match format {
            OutputFormat::Blend => project.save(path).map(|_| ()).map_err(backend),
            OutputFormat::Obj => self.with_export_meshes(|| {
                self.session
                    .with_python(|access| {
                        ObjExporter::builder()
                            .apply_transform(true)
                            .build()?
                            .export(access, path)
                    })
                    .map(|_| ())
                    .map_err(backend)
            }),
            OutputFormat::Usd | OutputFormat::Usda | OutputFormat::Usdc | OutputFormat::Usdz => {
                self.with_export_meshes(|| {
                    self.session
                        .with_python(|access| {
                            UsdExporter::builder()
                                .root_prim_path("/Asset")
                                .build()?
                                .export(access, path)
                        })
                        .map(|_| ())
                        .map_err(backend)
                })
            }
            OutputFormat::Glb | OutputFormat::Gltf | OutputFormat::Abc | OutputFormat::Fbx => self
                .with_export_meshes(|| project.export_default(path).map(|_| ()).map_err(backend)),
            _ => Err(Error::Unsupported(format!(
                "BlenderGenerator does not support output format {format:?}"
            ))),
        }
    }

    fn add_mesh(&self, name: &str, mesh: &Mesh, transform: Transform) -> Result<()> {
        self.session
            .with_python(|access| {
                let py = access.raw_python();
                let bpy = py.import("bpy")?;
                let data = bpy.getattr("data")?;
                let mesh_data = build_blender_mesh(py, &data, name, mesh)?;
                link_mesh_object(&bpy, &data, name, &mesh_data, transform)?;
                Ok(())
            })
            .map_err(backend)
    }

    fn snapshot(&self) -> Result<Scene> {
        self.session
            .with_python(|access| {
                let py = access.raw_python();
                let bpy = py.import("bpy")?;
                let objects = scene_objects(&bpy)?;
                let depsgraph = bpy::evaluated_depsgraph_get(py)?;
                let mut result = Vec::new();
                for object in objects.try_iter()? {
                    if let Some(mesh_object) = snapshot_mesh_object(access, &depsgraph, &object?)? {
                        result.push(mesh_object);
                    }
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
                materials::assign_material(py, &bpy, &object, material)?;
                Ok(())
            })
            .map_err(backend)
    }

    fn object_names(&self) -> Result<BTreeSet<String>> {
        self.session
            .with_python(|access| {
                let bpy = access.raw_python().import("bpy")?;
                let objects = scene_objects(&bpy)?;
                let mut names = BTreeSet::new();
                for object in objects.try_iter()? {
                    names.insert(object?.getattr("name")?.extract::<String>()?);
                }
                Ok(names)
            })
            .map_err(backend)
    }

    // Imported objects must be classified and configured in one Blender session operation.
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
                let objects = scene_objects(&bpy)?;
                let imported = collect_imported_objects(&objects, before)?;
                let classified = classify_imported_objects(&imported)?;
                let active = convert_and_join_meshes(py, &bpy, &objects, &classified.meshes)?;
                apply_imported_world_transform(py, &bpy, &active)?;
                remove_imported_empties(py, &bpy, &classified.empties)?;
                finalize_imported_object(py, &bpy, &active, name, transform, material)?;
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
        validation::validate_blender_recipe(recipe)?;
        let mut files = dependencies::input_files(&self.session, recipe)?;
        files.sort();
        files.dedup();
        Ok(files)
    }
}

pub(super) fn set_object_transform(
    object: &Bound<'_, PyAny>,
    transform: Transform,
) -> PyResult<()> {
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

pub(super) fn backend(error: impl fmt::Display) -> Error {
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
fn import_source(path: &Path) -> Result<PathBuf> {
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

struct ArtifactCollector {
    artifacts: Vec<ProducedArtifact>,
    paths: BTreeSet<PathBuf>,
}

impl ArtifactCollector {
    /// Initializes an artifact collector from pre-existing baked artifacts.
    fn new(artifacts: Vec<ProducedArtifact>) -> Self {
        let paths = artifacts
            .iter()
            .map(|artifact| artifact.path.clone())
            .collect();
        Self { artifacts, paths }
    }

    /// Appends exported artifacts whose relative path has not yet been recorded.
    fn push_unique(&mut self, exported: Vec<ProducedArtifact>) {
        for artifact in exported {
            if self.paths.insert(artifact.path.clone()) {
                self.artifacts.push(artifact);
            }
        }
    }

    /// Records any files newly created under `output_dir` since `before` for `format`.
    fn push_new_in_dir(
        &mut self,
        output_dir: &Path,
        before: &BTreeSet<PathBuf>,
        format: OutputFormat,
    ) -> Result<()> {
        for output in files_under(output_dir)?.difference(before) {
            if self.paths.insert(output.clone()) {
                self.artifacts
                    .push(ProducedArtifact::new(output.clone(), format));
            }
        }
        Ok(())
    }
}

struct ClassifiedImports<'a, 'py> {
    meshes: Vec<&'a Bound<'py, PyAny>>,
    empties: Vec<&'a Bound<'py, PyAny>>,
}

/// Validates recipe fields, Blender capabilities, requested formats, kind, and generator ID.
fn validate_recipe_capabilities(request: &GenerationRequest<'_>) -> Result<()> {
    request.recipe.validate(request.limits)?;
    validation::validate_blender_recipe(request.recipe)?;
    for format in request.formats {
        export::extension(*format)?;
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
    Ok(())
}

/// Validates Blender-specific extensions, resources, seed constraints, and bake specification.
fn prepare_blender_extensions(request: &GenerationRequest<'_>) -> Result<Option<BakeSpec>> {
    request
        .recipe
        .validate_extensions(&["blender:operations".into(), "blender:bake".into()])?;
    resources::validate(request.recipe)?;
    resources::validate_request_seed(request.recipe, request.seed)?;
    bake::parse_bake(request.recipe)
}

/// Looks up an optional material definition in `recipe` by ID.
fn recipe_material(recipe: &AssetRecipe, material_id: Option<&str>) -> Option<Material> {
    material_id.and_then(|id| recipe.materials.get(id).copied())
}

/// Executes the Blender bake pass when a bake specification is present.
fn run_bake_stage(
    session: &BlenderSession,
    request: &GenerationRequest<'_>,
    bake_spec: Option<&BakeSpec>,
) -> Result<BakeOutput> {
    if let Some(spec) = bake_spec {
        bake::apply(session, request, spec)
    } else {
        Ok(BakeOutput {
            artifacts: Vec::new(),
            metadata: BTreeMap::new(),
        })
    }
}

/// Builds output metadata with runtime versions and bake metadata.
fn build_generation_metadata(
    runtime_version: &str,
    baked_metadata: BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    let mut metadata = BTreeMap::new();
    metadata.insert("blender_version".into(), runtime_version.to_owned());
    metadata.insert("blr_version".into(), "0.2.0".into());
    metadata.extend(baked_metadata);
    metadata
}

/// Verifies evaluated scene counts against generation limits.
fn validate_scene_metrics(metrics: &GeometryStats, limits: &GenerationLimits) -> Result<()> {
    if metrics.objects > limits.max_objects
        || metrics.vertices > limits.max_vertices
        || metrics.triangles > limits.max_triangles
    {
        return Err(Error::InvalidRecipe(
            "evaluated Blender geometry exceeds generation limits".into(),
        ));
    }
    Ok(())
}

/// Sums the byte lengths of all regular files currently under `output_dir`.
fn directory_artifact_bytes(output_dir: &Path, overflow_message: &str) -> Result<u64> {
    files_under(output_dir)?
        .iter()
        .try_fold(0_u64, |total, path| {
            total
                .checked_add(fs::metadata(output_dir.join(path))?.len())
                .ok_or_else(|| Error::InvalidRecipe(overflow_message.into()))
        })
}

/// Computes remaining byte budget and cancellation options for native format exporters.
fn remaining_export_options(
    request: &GenerationRequest<'_>,
    overflow_message: &str,
) -> Result<ExportOptions> {
    let current_bytes = directory_artifact_bytes(request.output_dir, overflow_message)?;
    Ok(ExportOptions {
        max_bytes: request
            .limits
            .max_artifact_bytes
            .saturating_sub(current_bytes),
        cancellation: request.cancellation.clone(),
    })
}

/// Exports PLY or STL using the bounded native scene exporter.
fn export_native_scene_format(
    scene: &Scene,
    format: OutputFormat,
    request: &GenerationRequest<'_>,
    collector: &mut ArtifactCollector,
) -> Result<()> {
    let options = remaining_export_options(request, "artifact byte count overflow")?;
    let exported = simforge_format::export_scene_with_options(
        scene,
        format,
        request.output_dir,
        &request.recipe.name,
        &options,
    )?;
    collector.push_unique(exported);
    Ok(())
}

/// Enforces the per-artifact byte limit on a USDZ archive before normalizing ZIP timestamps.
fn finalize_usdz_export(path: &Path, max_artifact_bytes: u64) -> Result<()> {
    // Normalization reads the central directory, so the byte limit applies first.
    if fs::metadata(path)?.len() > max_artifact_bytes {
        return Err(Error::InvalidRecipe(format!(
            "artifact {} exceeds byte limit",
            path.display()
        )));
    }
    export::normalize_zip_timestamps(path)
}

/// Verifies per-artifact and total byte counts against `max_artifact_bytes`.
fn validate_artifact_byte_limits(
    output_dir: &Path,
    artifacts: &[ProducedArtifact],
    max_artifact_bytes: u64,
) -> Result<()> {
    let mut total_artifact_bytes = 0_u64;
    for artifact in artifacts {
        let artifact_path = output_dir.join(&artifact.path);
        let bytes = fs::metadata(&artifact_path)?.len();
        if bytes > max_artifact_bytes {
            return Err(Error::InvalidRecipe(format!(
                "artifact {} exceeds byte limit",
                artifact.path.display()
            )));
        }
        total_artifact_bytes = total_artifact_bytes
            .checked_add(bytes)
            .ok_or_else(|| Error::InvalidRecipe("artifact byte count overflow".into()))?;
    }
    if total_artifact_bytes > max_artifact_bytes {
        return Err(Error::InvalidRecipe(
            "total artifact bytes exceed generation limit".into(),
        ));
    }
    Ok(())
}

/// Creates and populates a Blender mesh datablock with geometry, UVs, and normals.
fn build_blender_mesh<'py>(
    py: Python<'py>,
    data: &Bound<'py, PyAny>,
    name: &str,
    mesh: &Mesh,
) -> PyResult<Bound<'py, PyAny>> {
    let mesh_data = data.getattr("meshes")?.call_method1("new", (name,))?;
    let vertices = PyList::new(py, mesh.positions.iter().map(|p| p.to_vec()))?;
    let faces = PyList::new(py, mesh.triangles.iter().map(|p| p.to_vec()))?;
    mesh_data.call_method1("from_pydata", (vertices, PyList::empty(py), faces))?;
    mesh_data.call_method0("update")?;
    apply_mesh_uvs(py, &mesh_data, mesh)?;
    apply_mesh_normals(py, &mesh_data, mesh)?;
    Ok(mesh_data)
}

/// Creates a `UVMap` layer on `mesh_data` when the source mesh carries UVs and triangles.
fn apply_mesh_uvs(py: Python<'_>, mesh_data: &Bound<'_, PyAny>, mesh: &Mesh) -> PyResult<()> {
    if mesh.uvs.is_empty() || mesh.triangles.is_empty() {
        return Ok(());
    }
    let uv_kwargs = PyDict::new(py);
    uv_kwargs.set_item("name", "UVMap")?;
    let uv_layer = mesh_data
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
    Ok(())
}

/// Assigns split custom normals on `mesh_data` when the source mesh carries normals and triangles.
fn apply_mesh_normals(py: Python<'_>, mesh_data: &Bound<'_, PyAny>, mesh: &Mesh) -> PyResult<()> {
    if mesh.normals.is_empty() || mesh.triangles.is_empty() {
        return Ok(());
    }
    let corner_normals = PyList::new(
        py,
        mesh.triangles
            .iter()
            .flat_map(|triangle| triangle.iter().map(|index| mesh.normals[*index as usize])),
    )?;
    mesh_data.call_method1("normals_split_custom_set", (corner_normals,))?;
    Ok(())
}

/// Creates a Blender object for `mesh_data`, links it to the active collection, and sets its transform.
fn link_mesh_object(
    bpy: &Bound<'_, PyAny>,
    data: &Bound<'_, PyAny>,
    name: &str,
    mesh_data: &Bound<'_, PyAny>,
    transform: Transform,
) -> PyResult<()> {
    let object = data
        .getattr("objects")?
        .call_method1("new", (name, mesh_data))?;
    bpy.getattr("context")?
        .getattr("collection")?
        .getattr("objects")?
        .call_method1("link", (&object,))?;
    set_object_transform(&object, transform)?;
    Ok(())
}

/// Evaluates one Blender mesh object into a world-space `MeshObject`, skipping non-meshes.
fn snapshot_mesh_object(
    access: SessionAccess<'_, '_>,
    depsgraph: &Depsgraph,
    object: &Bound<'_, PyAny>,
) -> BlResult<Option<MeshObject>> {
    if object.getattr("type")?.extract::<String>()? != "MESH" {
        return Ok(None);
    }
    let name = object.getattr("name")?.extract::<String>()?;
    let object_handle = Object::from_name(access, &name)?;
    let snapshot = object_handle.mesh_snapshot(
        access,
        MeshSnapshotSource::Evaluated(depsgraph),
        MeshCoordinateSpace::World,
        &MeshSnapshotOptions::default(),
    )?;
    let mesh = mesh_from_snapshot(snapshot);
    let mut mesh_object = MeshObject::new(name, mesh);
    mesh_object.material = read_object_material(object);
    Ok(Some(mesh_object))
}

/// Converts a BLR `MeshSnapshot` into a `Mesh`, fixing winding on mirrored objects.
fn mesh_from_snapshot(snapshot: MeshSnapshot) -> Mesh {
    let mirrored = snapshot.mirrored;
    Mesh::new(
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
    )
}

/// Reads an object's active Blender material when present and convertible.
fn read_object_material(object: &Bound<'_, PyAny>) -> Option<Material> {
    let value = object.getattr("active_material").ok()?;
    if value.is_none() {
        None
    } else {
        materials::read_material(&value).ok()
    }
}

/// Returns the active Blender scene's `objects` collection.
fn scene_objects<'py>(bpy: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    bpy.getattr("context")?.getattr("scene")?.getattr("objects")
}

/// Sets the active view-layer object in Blender.
fn set_active_object(bpy: &Bound<'_, PyAny>, object: &Bound<'_, PyAny>) -> PyResult<()> {
    bpy.getattr("context")?
        .getattr("view_layer")?
        .getattr("objects")?
        .setattr("active", object)
}

/// Invokes a `bpy.ops.object.<op>` operator with optional keyword arguments.
fn call_object_operator(
    bpy: &Bound<'_, PyAny>,
    op: &str,
    kwargs: Option<&Bound<'_, PyDict>>,
) -> PyResult<()> {
    let operator = bpy.getattr("ops")?.getattr("object")?.getattr(op)?;
    match kwargs {
        Some(kwargs) => operator.call((), Some(kwargs))?,
        None => operator.call0()?,
    };
    Ok(())
}

/// Collects scene objects created after `before` and rejects empty imports.
fn collect_imported_objects<'py>(
    objects: &Bound<'py, PyAny>,
    before: &BTreeSet<String>,
) -> BlResult<Vec<Bound<'py, PyAny>>> {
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
    Ok(imported)
}

/// Partitions imported objects into meshes and empties, rejecting unsupported object types.
fn classify_imported_objects<'a, 'py>(
    imported: &'a [Bound<'py, PyAny>],
) -> BlResult<ClassifiedImports<'a, 'py>> {
    let mut meshes = Vec::new();
    let mut empties = Vec::new();
    for object in imported {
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
    Ok(ClassifiedImports { meshes, empties })
}

/// Clears selection across all objects in the active scene.
fn deselect_scene_objects(objects: &Bound<'_, PyAny>) -> PyResult<()> {
    for object in objects.try_iter()? {
        object?.call_method1("select_set", (false,))?;
    }
    Ok(())
}

/// Selects imported meshes for conversion and returns their original Blender names.
fn select_meshes_for_conversion(
    bpy: &Bound<'_, PyAny>,
    objects: &Bound<'_, PyAny>,
    meshes: &[&Bound<'_, PyAny>],
) -> BlResult<Vec<String>> {
    let Some(initial_active) = meshes.first() else {
        return Err(BlError::ValueError(
            "static import completed without mesh objects".into(),
        ));
    };
    deselect_scene_objects(objects)?;
    for object in meshes {
        object.call_method1("select_set", (true,))?;
    }
    set_active_object(bpy, initial_active)?;
    let mesh_names = meshes
        .iter()
        .map(|object| object.getattr("name")?.extract::<String>())
        .collect::<PyResult<Vec<_>>>()?;
    Ok(mesh_names)
}

/// Re-acquires converted mesh objects by name and marks them selected.
fn collect_converted_meshes<'py>(
    bpy: &Bound<'py, PyAny>,
    mesh_names: Vec<String>,
) -> BlResult<Vec<Bound<'py, PyAny>>> {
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
    Ok(converted_meshes)
}

/// Converts selected imported meshes to baked meshes and joins them into one active object.
fn convert_and_join_meshes<'py>(
    py: Python<'py>,
    bpy: &Bound<'py, PyAny>,
    objects: &Bound<'py, PyAny>,
    meshes: &[&Bound<'py, PyAny>],
) -> BlResult<Bound<'py, PyAny>> {
    let mesh_names = select_meshes_for_conversion(bpy, objects, meshes)?;
    let convert_kwargs = PyDict::new(py);
    convert_kwargs.set_item("target", "MESH")?;
    call_object_operator(bpy, "convert", Some(&convert_kwargs))?;
    let converted_meshes = collect_converted_meshes(bpy, mesh_names)?;
    let count = converted_meshes.len();
    let Some(active) = converted_meshes.into_iter().next() else {
        return Err(BlError::ValueError(
            "Blender conversion removed every imported mesh object".into(),
        ));
    };
    set_active_object(bpy, &active)?;
    if count > 1 {
        call_object_operator(bpy, "join", None)?;
    }
    Ok(active)
}

/// Detaches `active` from its parent while keeping its world matrix, then applies transforms.
fn apply_imported_world_transform(
    py: Python<'_>,
    bpy: &Bound<'_, PyAny>,
    active: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let world = active.getattr("matrix_world")?.call_method0("copy")?;
    active.setattr("parent", py.None())?;
    active.setattr("matrix_world", &world)?;
    let kwargs = PyDict::new(py);
    kwargs.set_item("location", true)?;
    kwargs.set_item("rotation", true)?;
    kwargs.set_item("scale", true)?;
    call_object_operator(bpy, "transform_apply", Some(&kwargs))
}

/// Unlinks and removes empty helper objects created during import.
fn remove_imported_empties(
    py: Python<'_>,
    bpy: &Bound<'_, PyAny>,
    empties: &[&Bound<'_, PyAny>],
) -> PyResult<()> {
    let remove_kwargs = PyDict::new(py);
    remove_kwargs.set_item("do_unlink", true)?;
    for object in empties {
        bpy.getattr("data")?.getattr("objects")?.call_method(
            "remove",
            (*object,),
            Some(&remove_kwargs),
        )?;
    }
    Ok(())
}

/// Renames the joined imported mesh, assigns any material, and applies its target transform.
fn finalize_imported_object(
    py: Python<'_>,
    bpy: &Bound<'_, PyAny>,
    active: &Bound<'_, PyAny>,
    name: &str,
    transform: Transform,
    material: Option<Material>,
) -> PyResult<()> {
    active.setattr("name", name)?;
    if let Some(material) = material {
        materials::assign_material(py, bpy, active, material)?;
    }
    set_object_transform(active, transform)
}

/// Collects regular-file paths under `root` relative to `root`, rejecting symlinks.
fn files_under(root: &Path) -> Result<BTreeSet<PathBuf>> {
    let mut files = BTreeSet::new();
    visit_output_dir(root, root, &mut files)?;
    Ok(files)
}

/// Recursively walks `directory` and inserts regular-file paths relative to `root`.
fn visit_output_dir(root: &Path, directory: &Path, files: &mut BTreeSet<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        visit_output_entry(root, &entry, files)?;
    }
    Ok(())
}

/// Processes one directory entry under `root`, recursing into subdirectories or recording files.
fn visit_output_entry(
    root: &Path,
    entry: &fs::DirEntry,
    files: &mut BTreeSet<PathBuf>,
) -> Result<()> {
    let kind = entry.file_type()?;
    if kind.is_symlink() {
        return Err(Error::Backend(format!(
            "backend created symlink output: {}",
            entry.path().display()
        )));
    }
    if kind.is_dir() {
        visit_output_dir(root, &entry.path(), files)?;
    } else if kind.is_file() {
        let relative = entry
            .path()
            .strip_prefix(root)
            .map_err(|e| Error::Backend(e.to_string()))?
            .to_path_buf();
        files.insert(relative);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs as unix_fs;

    use super::*;
    use simforge_core::{CancellationToken, Seed};

    #[test]
    fn blender_extensions_are_explicit_and_safe_stems_are_path_free() {
        assert_eq!(
            export::extension(OutputFormat::Usdz).expect("USDZ has a Blender extension"),
            "usdz"
        );
        assert_eq!(
            export::extension(OutputFormat::Sdf).expect("SDF has a Blender extension"),
            "sdf"
        );
        assert_eq!(safe_stem("../../a b"), "______a_b");
    }

    #[test]
    fn capabilities_cover_every_format_and_reject_foreign_kinds_and_generators() {
        let formats = OutputFormat::ALL;
        let limits = GenerationLimits::default();
        let cancellation = CancellationToken::new();
        let output = Path::new("unused");
        let check = |recipe: &AssetRecipe| {
            validate_recipe_capabilities(&GenerationRequest::new(
                recipe,
                output,
                formats,
                Seed(0),
                &limits,
                &cancellation,
            ))
        };
        let mut recipe = AssetRecipe::cube("capabilities", [1.0; 3]);
        recipe.generator = "blender".into();
        for kind in [AssetKind::Geometry, AssetKind::Model, AssetKind::Scene] {
            recipe.kind = kind;
            check(&recipe).expect("every format and geometric kind is supported");
        }
        for kind in [
            AssetKind::Material,
            AssetKind::Image,
            AssetKind::Articulation,
        ] {
            recipe.kind = kind;
            let error = check(&recipe).expect_err("a non-geometric kind is refused");
            assert!(
                matches!(&error, Error::Unsupported(message) if message.contains("does not generate")),
                "{kind:?}: {error}"
            );
        }
        recipe.kind = AssetKind::Model;
        recipe.generator = "native".into();
        let error = check(&recipe).expect_err("another generator's recipe is refused");
        assert!(
            matches!(&error, Error::InvalidRecipe(message) if message.contains("\"native\"")),
            "{error}"
        );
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
        unix_fs::symlink(&target, &link).expect("create import symlink");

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
