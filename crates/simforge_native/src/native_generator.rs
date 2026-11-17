#[cfg(test)]
use std::collections::BTreeMap;
use std::fs;

use super::graph_eval;
use super::quality::{self, NativeQualityAnalysis, ObjectQuality};

use serde::{Deserialize, Serialize};
use simforge_core::{
    AssetRecipe, CancellationToken, Error, ExecutionModel, GenerationLimits, GenerationOutput,
    GenerationRequest, Generator, GeneratorDescriptor, GeometrySource, GeometryStats, Mesh,
    MeshObject, ObjectSpec, OutputFormat, ProducedArtifact, Result, Scene, Seed, Transform,
};
use simforge_format::ExportOptions;
#[cfg(test)]
use simforge_graph::{Graph, Operation};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const NATIVE_EXTENSIONS: &[String] = &[];

/// Bounded geometry metrics and canonical recipe identity from native evaluation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct NativeAnalysis {
    /// Schema version of this analysis report (currently 1).
    pub schema_version: u32,
    /// Canonical hash of the analyzed recipe.
    pub recipe_hash: String,
    /// Descriptor of the generator used for native evaluation.
    pub generator: GeneratorDescriptor,
    /// Seed used to derive deterministic geometry streams.
    pub seed: Seed,
    /// Object, vertex, triangle, and bounds metrics from evaluated geometry.
    pub metrics: GeometryStats,
}

/// Portable CPU geometry generator. Geometry and final object transforms are baked into the scene.
#[derive(Clone, Copy, Debug, Default)]
pub struct NativeGenerator;

impl NativeGenerator {
    /// Creates the stateless native generator.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl Generator for NativeGenerator {
    fn descriptor(&self) -> GeneratorDescriptor {
        GeneratorDescriptor::new(
            "native",
            VERSION,
            vec![
                OutputFormat::Obj,
                OutputFormat::Stl,
                OutputFormat::Ply,
                OutputFormat::Glb,
                OutputFormat::Gltf,
                OutputFormat::Sdf,
            ],
            ExecutionModel::InProcess,
        )
    }

    #[allow(clippy::unnecessary_debug_formatting)] // Preserve quoted paths in backend errors.
    fn generate(&self, request: &GenerationRequest<'_>) -> Result<GenerationOutput> {
        validate_generation_request(request)?;
        let recipe = request.recipe;
        let (scene, metrics) = evaluate_native_scene(
            recipe,
            request.seed,
            request.limits,
            Some(request.cancellation),
        )?;
        let mut artifacts = Vec::new();
        let mut remaining_bytes = request.limits.max_artifact_bytes;
        for format in request.formats {
            let produced = export_format(request, &scene, &recipe.name, *format, remaining_bytes)?;
            remaining_bytes =
                subtract_artifact_bytes(remaining_bytes, artifact_bytes(request, &produced)?)?;
            artifacts.extend(produced);
        }
        let mut output = GenerationOutput::new(artifacts, metrics);
        output.metadata = recipe.metadata.clone();
        Ok(output)
    }
}

#[allow(clippy::unnecessary_debug_formatting)] // Preserve quoted paths in backend errors.
fn validate_generation_request(request: &GenerationRequest<'_>) -> Result<()> {
    request.cancellation.check()?;
    let recipe = request.recipe;
    validate_native_recipe(recipe, request.limits)?;
    let supported = NativeGenerator.descriptor().formats;
    for format in request.formats {
        if !supported.contains(format) {
            return Err(Error::Unsupported(format!(
                "native generator does not export {format:?}"
            )));
        }
    }
    Ok(())
}

fn export_format(
    request: &GenerationRequest<'_>,
    scene: &Scene,
    name: &str,
    format: OutputFormat,
    max_bytes: u64,
) -> Result<Vec<ProducedArtifact>> {
    request.cancellation.check()?;
    let options = ExportOptions {
        max_bytes,
        cancellation: request.cancellation.clone(),
    };
    simforge_format::export_scene_with_options(scene, format, request.output_dir, name, &options)
}

#[allow(clippy::unnecessary_debug_formatting)] // Preserve quoted paths in backend errors.
fn artifact_bytes(request: &GenerationRequest<'_>, artifacts: &[ProducedArtifact]) -> Result<u64> {
    let mut used_bytes = 0_u64;
    for artifact in artifacts {
        request.cancellation.check()?;
        let metadata = fs::symlink_metadata(request.output_dir.join(&artifact.path))?;
        if !metadata.file_type().is_file() {
            return Err(Error::Backend(format!(
                "exporter returned non-file artifact {:?}",
                artifact.path
            )));
        }
        used_bytes = used_bytes
            .checked_add(metadata.len())
            .ok_or_else(|| Error::InvalidRecipe("artifact byte count overflow".into()))?;
    }
    Ok(used_bytes)
}

fn subtract_artifact_bytes(remaining: u64, used: u64) -> Result<u64> {
    remaining
        .checked_sub(used)
        .ok_or_else(|| Error::InvalidRecipe("generated artifacts exceed byte limit".into()))
}

/// Evaluate a recipe into a scene using deterministic streams derived from `seed`.
///
/// # Errors
///
/// Returns an error when validation, graph, mesh, or generation-limit checks fail, or when
/// the recipe selects a non-native backend, declares unsupported extensions, or contains
/// imported geometry.
pub fn evaluate(recipe: &AssetRecipe, seed: Seed, limits: &GenerationLimits) -> Result<Scene> {
    evaluate_cancellable(recipe, seed, limits, &CancellationToken::new())
}

/// Evaluate a recipe into a scene while checking cooperative cancellation.
///
/// Cancellation is checked before recipe validation and during bounded geometry work.
/// Recipe and structural mesh/scene validation, and cloning a recipe's raw mesh, are
/// bounded by `limits` but are not interruptible. A final check rejects cancellation
/// observed after successful evaluation and before this function returns; a request racing
/// with the final check may still arrive after the function returns.
///
/// # Errors
///
/// Returns [`Error::Cancelled`] when cancellation is requested, or an error when
/// validation, graph, mesh, or generation-limit checks fail, or when the recipe selects a
/// non-native backend, declares unsupported extensions, or contains imported geometry.
pub fn evaluate_cancellable(
    recipe: &AssetRecipe,
    seed: Seed,
    limits: &GenerationLimits,
    cancellation: &CancellationToken,
) -> Result<Scene> {
    cancellation.check()?;
    validate_native_recipe(recipe, limits)?;
    let (scene, _) = evaluate_native_scene(recipe, seed, limits, Some(cancellation))?;
    cancellation.check()?;
    Ok(scene)
}

/// Analyze a native recipe without exporting artifacts or writing files.
///
/// # Errors
///
/// Returns an error when the recipe is invalid or native evaluation fails.
pub fn analyze(
    recipe: &AssetRecipe,
    seed: Seed,
    limits: &GenerationLimits,
) -> Result<NativeAnalysis> {
    analyze_cancellable(recipe, seed, limits, &CancellationToken::new())
}

/// Analyze a native recipe, checking cancellation during bounded geometry work.
///
/// Cancellation is checked before and after canonical recipe hashing. The
/// serialization and hashing operation itself is not interruptible.
///
/// # Errors
///
/// Returns [`Error::Cancelled`] when cancellation is requested, or an error when
/// validation, hashing, or native evaluation fails.
pub fn analyze_cancellable(
    recipe: &AssetRecipe,
    seed: Seed,
    limits: &GenerationLimits,
    cancellation: &CancellationToken,
) -> Result<NativeAnalysis> {
    cancellation.check()?;
    validate_native_recipe(recipe, limits)?;
    let (_, metrics) = evaluate_native_scene(recipe, seed, limits, Some(cancellation))?;
    cancellation.check()?;
    let recipe_hash = recipe.canonical_hash()?;
    cancellation.check()?;
    Ok(NativeAnalysis {
        schema_version: 1,
        recipe_hash,
        generator: NativeGenerator.descriptor(),
        seed,
        metrics,
    })
}

/// Analyze native recipe geometry and its per-object mesh quality.
///
/// The existing [`NativeAnalysis`] report remains unchanged; this opt-in report adds
/// ordered quality diagnostics for each evaluated object.
///
/// # Errors
///
/// Returns an error when native validation/evaluation or per-object quality analysis fails.
pub fn analyze_quality(
    recipe: &AssetRecipe,
    seed: Seed,
    limits: &GenerationLimits,
) -> Result<NativeQualityAnalysis> {
    analyze_quality_cancellable(recipe, seed, limits, &CancellationToken::new())
}

/// Analyze native recipe geometry and per-object mesh quality with cooperative cancellation.
///
/// Recipe validation and canonical hashing are not interruptible. Evaluation and quality
/// analysis check the token during bounded geometry work.
///
/// # Errors
///
/// Returns [`Error::Cancelled`] when cancellation is requested, or an error when native
/// validation/evaluation, hashing, or per-object quality analysis fails.
pub fn analyze_quality_cancellable(
    recipe: &AssetRecipe,
    seed: Seed,
    limits: &GenerationLimits,
    cancellation: &CancellationToken,
) -> Result<NativeQualityAnalysis> {
    cancellation.check()?;
    validate_native_recipe(recipe, limits)?;
    let (scene, metrics) = evaluate_native_scene(recipe, seed, limits, Some(cancellation))?;
    cancellation.check()?;
    let recipe_hash = recipe.canonical_hash()?;
    cancellation.check()?;
    let objects = analyze_scene_objects(&scene, limits, cancellation)?;
    cancellation.check()?;
    Ok(NativeQualityAnalysis {
        schema_version: 1,
        recipe_hash,
        generator: NativeGenerator.descriptor(),
        seed,
        metrics,
        objects,
    })
}

fn analyze_scene_objects(
    scene: &Scene,
    limits: &GenerationLimits,
    cancellation: &CancellationToken,
) -> Result<Vec<ObjectQuality>> {
    let mut objects = Vec::with_capacity(scene.objects.len());
    for object in &scene.objects {
        cancellation.check()?;
        objects.push(ObjectQuality {
            name: object.name.clone(),
            quality: quality::mesh_quality_cancellable(&object.mesh, limits, cancellation)?,
        });
    }
    cancellation.check()?;
    Ok(objects)
}

fn validate_native_recipe(recipe: &AssetRecipe, limits: &GenerationLimits) -> Result<()> {
    recipe.validate(limits)?;
    if recipe.generator != "native" {
        return Err(Error::Unsupported(format!(
            "native generator cannot process generator {:?}",
            recipe.generator
        )));
    }
    recipe.validate_extensions(NATIVE_EXTENSIONS)?;
    Ok(())
}

#[allow(clippy::unnecessary_debug_formatting)] // Preserve quoted import paths in error messages.
fn evaluate_native_scene(
    recipe: &AssetRecipe,
    seed: Seed,
    limits: &GenerationLimits,
    cancellation: Option<&CancellationToken>,
) -> Result<(Scene, GeometryStats)> {
    let mut scene = Scene::default();
    let mut totals = SceneTotals::default();
    let context = SceneEvaluation {
        recipe,
        seed,
        limits,
        cancellation,
    };
    for (index, object) in recipe.objects.iter().enumerate() {
        append_scene_object(&mut scene, &mut totals, &context, object, index)?;
    }
    let metrics = scene.validate()?;
    validate_scene_metrics(&metrics, limits)?;
    Ok((scene, metrics))
}

#[derive(Default)]
struct SceneTotals {
    vertices: usize,
    triangles: usize,
}

struct SceneEvaluation<'a> {
    recipe: &'a AssetRecipe,
    seed: Seed,
    limits: &'a GenerationLimits,
    cancellation: Option<&'a CancellationToken>,
}

fn append_scene_object(
    scene: &mut Scene,
    totals: &mut SceneTotals,
    context: &SceneEvaluation<'_>,
    object: &ObjectSpec,
    index: usize,
) -> Result<()> {
    if let Some(token) = context.cancellation {
        token.check()?;
    }
    let mesh_object = evaluate_scene_object(context, object, index)?;
    totals.vertices = add_scene_count(
        totals.vertices,
        mesh_object.mesh.positions.len(),
        "scene vertex count overflow",
    )?;
    totals.triangles = add_scene_count(
        totals.triangles,
        mesh_object.mesh.triangles.len(),
        "scene triangle count overflow",
    )?;
    if totals.vertices > context.limits.max_vertices
        || totals.triangles > context.limits.max_triangles
    {
        return Err(Error::InvalidRecipe(
            "scene geometry exceeds generation limits".into(),
        ));
    }
    scene.objects.push(mesh_object);
    Ok(())
}

fn validate_scene_metrics(metrics: &GeometryStats, limits: &GenerationLimits) -> Result<()> {
    if metrics.vertices > limits.max_vertices || metrics.triangles > limits.max_triangles {
        return Err(Error::InvalidRecipe(
            "scene geometry exceeds generation limits".into(),
        ));
    }
    Ok(())
}

#[allow(clippy::unnecessary_debug_formatting)] // Preserve quoted import paths in backend errors.
fn evaluate_scene_object(
    context: &SceneEvaluation<'_>,
    object: &ObjectSpec,
    index: usize,
) -> Result<MeshObject> {
    let geometry = match &object.geometry {
        GeometrySource::Graph { graph } => graph_eval::evaluate_graph_inner(
            graph,
            context.seed.derive("object", index as u64),
            context.limits,
            context.cancellation,
        )?,
        GeometrySource::Mesh { mesh } => {
            checked_mesh_clone(mesh, context.limits, context.cancellation)?
        }
        GeometrySource::Import { path } => {
            return Err(Error::Unsupported(format!(
                "native generator does not import {path:?}"
            )));
        }
        _ => {
            return Err(Error::Unsupported(
                "native generator does not support this geometry source".into(),
            ));
        }
    };
    let mesh = transform_mesh(geometry, &object.transform, context.cancellation)?;
    enforce_mesh_limits(&mesh, context.limits)?;
    let material = object
        .material
        .as_ref()
        .and_then(|name| context.recipe.materials.get(name))
        .copied();
    let mut mesh_object = MeshObject::new(object.name.clone(), mesh);
    mesh_object.material = material;
    Ok(mesh_object)
}

fn add_scene_count(total: usize, count: usize, message: &str) -> Result<usize> {
    total
        .checked_add(count)
        .ok_or_else(|| Error::InvalidRecipe(message.into()))
}

pub(super) fn transform_mesh(
    mut mesh: Mesh,
    transform: &Transform,
    cancellation: Option<&CancellationToken>,
) -> Result<Mesh> {
    transform.validate()?;
    let [sx, sy, sz] = transform.scale;
    let [rx, ry, rz] = transform.rotation_xyz;
    let (sin_x, cos_x) = rx.sin_cos();
    let (sin_y, cos_y) = ry.sin_cos();
    let (sin_z, cos_z) = rz.sin_cos();
    // Rz * Ry * Rx, corresponding to extrinsic XYZ rotations.
    let matrix = [
        [
            cos_z * cos_y,
            cos_z * sin_y * sin_x - sin_z * cos_x,
            cos_z * sin_y * cos_x + sin_z * sin_x,
        ],
        [
            sin_z * cos_y,
            sin_z * sin_y * sin_x + cos_z * cos_x,
            sin_z * sin_y * cos_x - cos_z * sin_x,
        ],
        [-sin_y, cos_y * sin_x, cos_y * cos_x],
    ];
    transform_positions(
        &mut mesh,
        matrix,
        [sx, sy, sz],
        transform.translation,
        cancellation,
    )?;
    transform_normals(&mut mesh, matrix, [sx, sy, sz], cancellation)?;
    reverse_reflected_triangles(&mut mesh, [sx, sy, sz], cancellation)?;
    Ok(mesh)
}

fn transform_positions(
    mesh: &mut Mesh,
    matrix: [[f64; 3]; 3],
    scale: [f64; 3],
    translation: [f64; 3],
    cancellation: Option<&CancellationToken>,
) -> Result<()> {
    for (index, point) in mesh.positions.iter_mut().enumerate() {
        check_every(index, 4096, cancellation)?;
        let p = [
            point[0] * scale[0],
            point[1] * scale[1],
            point[2] * scale[2],
        ];
        *point = add(mul_mat_vec(matrix, p), translation);
        if point.iter().any(|v| !v.is_finite()) {
            return Err(Error::InvalidRecipe(
                "transform produced nonfinite position".into(),
            ));
        }
    }
    Ok(())
}

fn transform_normals(
    mesh: &mut Mesh,
    matrix: [[f64; 3]; 3],
    scale: [f64; 3],
    cancellation: Option<&CancellationToken>,
) -> Result<()> {
    if mesh.normals.len() == mesh.positions.len() && !mesh.normals.is_empty() {
        for (index, normal) in mesh.normals.iter_mut().enumerate() {
            check_every(index, 4096, cancellation)?;
            let n = inverse_scale_normal(*normal, scale)?;
            *normal = normalize(mul_mat_vec(matrix, n))?;
        }
    }
    Ok(())
}

fn reverse_reflected_triangles(
    mesh: &mut Mesh,
    scale: [f64; 3],
    cancellation: Option<&CancellationToken>,
) -> Result<()> {
    let reflected =
        scale[0].is_sign_negative() ^ scale[1].is_sign_negative() ^ scale[2].is_sign_negative();
    if reflected {
        for (index, tri) in mesh.triangles.iter_mut().enumerate() {
            check_every(index, 4096, cancellation)?;
            tri.swap(1, 2);
        }
    }
    Ok(())
}

pub(super) fn mesh_with_normals(
    positions: Vec<[f64; 3]>,
    triangles: Vec<[u32; 3]>,
    mut normals: Vec<[f64; 3]>,
    uvs: Vec<[f64; 2]>,
    cancellation: Option<&CancellationToken>,
) -> Result<Mesh> {
    if normals.is_empty() {
        normals = vertex_normals(&positions, &triangles, cancellation)?;
    }
    let mut mesh = Mesh::new(positions, triangles);
    mesh.normals = normals;
    mesh.uvs = uvs;
    Ok(mesh)
}

pub(super) fn vertex_normals(
    positions: &[[f64; 3]],
    triangles: &[[u32; 3]],
    cancellation: Option<&CancellationToken>,
) -> Result<Vec<[f64; 3]>> {
    let mut normals = vec![[0.0; 3]; positions.len()];
    let mut normal_scales = vec![f64::NEG_INFINITY; positions.len()];
    for (index, tri) in triangles.iter().enumerate() {
        check_every(index, 4096, cancellation)?;
        accumulate_triangle_normals(positions, tri, &mut normals, &mut normal_scales)?;
    }
    normalize_vertex_normals(normals, cancellation)
}

fn accumulate_triangle_normals(
    positions: &[[f64; 3]],
    tri: &[u32; 3],
    normals: &mut [[f64; 3]],
    normal_scales: &mut [f64],
) -> Result<()> {
    let a = *positions
        .get(tri[0] as usize)
        .ok_or_else(|| Error::InvalidRecipe("triangle index out of bounds".into()))?;
    let b = *positions
        .get(tri[1] as usize)
        .ok_or_else(|| Error::InvalidRecipe("triangle index out of bounds".into()))?;
    let c = *positions
        .get(tri[2] as usize)
        .ok_or_else(|| Error::InvalidRecipe("triangle index out of bounds".into()))?;
    let (n, log_area) = triangle_normal_and_log_area(a, b, c)?;
    for index in tri {
        accumulate_weighted_normal(
            &mut normals[*index as usize],
            &mut normal_scales[*index as usize],
            n,
            log_area,
        );
    }
    Ok(())
}

fn normalize_vertex_normals(
    normals: Vec<[f64; 3]>,
    cancellation: Option<&CancellationToken>,
) -> Result<Vec<[f64; 3]>> {
    let mut normalized = Vec::with_capacity(normals.len());
    for (index, normal) in normals.into_iter().enumerate() {
        check_every(index, 4096, cancellation)?;
        normalized.push(normalize(normal)?);
    }
    Ok(normalized)
}

pub(super) fn enforce_mesh_limits(mesh: &Mesh, limits: &GenerationLimits) -> Result<()> {
    if mesh.positions.len() > limits.max_vertices {
        return Err(Error::InvalidRecipe("mesh exceeds vertex limit".into()));
    }
    if mesh.triangles.len() > limits.max_triangles {
        return Err(Error::InvalidRecipe("mesh exceeds triangle limit".into()));
    }
    u32_index(mesh.positions.len())?;
    Ok(())
}
fn checked_mesh_clone(
    mesh: &Mesh,
    limits: &GenerationLimits,
    cancellation: Option<&CancellationToken>,
) -> Result<Mesh> {
    enforce_mesh_limits(mesh, limits)?;
    mesh.validate()?;
    let mut clone = mesh.clone();
    if clone.normals.is_empty() {
        clone.normals = vertex_normals(&clone.positions, &clone.triangles, cancellation)?;
    }
    Ok(clone)
}
/// Check `cancellation` at every `interval`th `index`, starting with the first.
pub(super) fn check_every(
    index: usize,
    interval: usize,
    cancellation: Option<&CancellationToken>,
) -> Result<()> {
    if index.is_multiple_of(interval)
        && let Some(token) = cancellation
    {
        token.check()?;
    }
    Ok(())
}

pub(super) fn u32_index(value: usize) -> Result<u32> {
    u32::try_from(value).map_err(|_| Error::InvalidRecipe("mesh exceeds u32 index range".into()))
}
pub(super) fn normalize(v: [f64; 3]) -> Result<[f64; 3]> {
    if v.iter().any(|component| !component.is_finite()) {
        return Err(Error::InvalidRecipe(
            "geometry contains degenerate or nonfinite normal".into(),
        ));
    }
    let scale = v
        .iter()
        .map(|component| component.abs())
        .fold(0.0, f64::max);
    if scale == 0.0 {
        return Err(Error::InvalidRecipe(
            "geometry contains degenerate or nonfinite normal".into(),
        ));
    }
    let scaled = [v[0] / scale, v[1] / scale, v[2] / scale];
    let length = norm(scaled);
    Ok([scaled[0] / length, scaled[1] / length, scaled[2] / length])
}
fn norm(v: [f64; 3]) -> f64 {
    v[0].hypot(v[1]).hypot(v[2])
}

fn inverse_scale_normal(normal: [f64; 3], scale: [f64; 3]) -> Result<[f64; 3]> {
    if normal.iter().any(|component| !component.is_finite()) {
        return Err(Error::InvalidRecipe(
            "geometry contains degenerate or nonfinite normal".into(),
        ));
    }
    let log_magnitudes = [0, 1, 2].map(|axis| {
        if normal[axis] == 0.0 {
            f64::NEG_INFINITY
        } else {
            normal[axis].abs().ln() - scale[axis].abs().ln()
        }
    });
    let max_log = log_magnitudes.into_iter().fold(f64::NEG_INFINITY, f64::max);
    if !max_log.is_finite() {
        return Err(Error::InvalidRecipe(
            "geometry contains degenerate or nonfinite normal".into(),
        ));
    }
    Ok([0, 1, 2].map(|axis| {
        if normal[axis] == 0.0 {
            0.0
        } else {
            let magnitude = (log_magnitudes[axis] - max_log).exp();
            if normal[axis].is_sign_negative() ^ scale[axis].is_sign_negative() {
                -magnitude
            } else {
                magnitude
            }
        }
    }))
}

fn triangle_normal_and_log_area(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> Result<([f64; 3], f64)> {
    if let Some(result) = raw_triangle_normal_and_log_area(a, b, c)? {
        return Ok(result);
    }
    scaled_triangle_normal_and_log_area(a, b, c)
}

fn raw_triangle_normal_and_log_area(
    a: [f64; 3],
    b: [f64; 3],
    c: [f64; 3],
) -> Result<Option<([f64; 3], f64)>> {
    let first_raw_edge = sub(b, a);
    let second_raw_edge = sub(c, a);
    if first_raw_edge
        .iter()
        .chain(&second_raw_edge)
        .all(|component| component.is_finite())
    {
        let raw_cross = cross(first_raw_edge, second_raw_edge);
        if raw_cross.iter().all(|component| component.is_finite()) {
            let area_scale = norm(raw_cross);
            if area_scale.is_finite() && area_scale > 0.0 {
                return Ok(Some((normalize(raw_cross)?, area_scale.ln())));
            }
        }
    }
    Ok(None)
}

fn scaled_triangle_normal_and_log_area(
    a: [f64; 3],
    b: [f64; 3],
    c: [f64; 3],
) -> Result<([f64; 3], f64)> {
    let (first_edge_direction, first_log_length) = edge_direction(a, b)?;
    let (second_edge_direction, second_log_length) = edge_direction(a, c)?;
    let cross_edges = cross(first_edge_direction, second_edge_direction);
    let sine = norm(cross_edges);
    if !sine.is_finite() || sine == 0.0 {
        return Err(Error::InvalidRecipe(
            "geometry contains degenerate triangle".into(),
        ));
    }
    Ok((
        [
            cross_edges[0] / sine,
            cross_edges[1] / sine,
            cross_edges[2] / sine,
        ],
        first_log_length + second_log_length + sine.ln(),
    ))
}

fn edge_direction(a: [f64; 3], b: [f64; 3]) -> Result<([f64; 3], f64)> {
    let log_magnitudes = [0, 1, 2].map(|axis| difference_log(a[axis], b[axis]));
    let max_log = log_magnitudes.into_iter().fold(f64::NEG_INFINITY, f64::max);
    if !max_log.is_finite() {
        return Err(Error::InvalidRecipe(
            "geometry contains degenerate triangle".into(),
        ));
    }
    let scaled = [0, 1, 2].map(|axis| {
        let magnitude = (log_magnitudes[axis] - max_log).exp();
        if b[axis] < a[axis] {
            -magnitude
        } else {
            magnitude
        }
    });
    let length = norm(scaled);
    Ok((
        [scaled[0] / length, scaled[1] / length, scaled[2] / length],
        max_log + length.ln(),
    ))
}

fn accumulate_weighted_normal(
    accumulated: &mut [f64; 3],
    accumulated_log_scale: &mut f64,
    normal: [f64; 3],
    log_area: f64,
) {
    if log_area > *accumulated_log_scale {
        let rescale = (*accumulated_log_scale - log_area).exp();
        for axis in 0..3 {
            accumulated[axis] = accumulated[axis] * rescale + normal[axis];
        }
        *accumulated_log_scale = log_area;
    } else {
        let weight = (log_area - *accumulated_log_scale).exp();
        for axis in 0..3 {
            accumulated[axis] += normal[axis] * weight;
        }
    }
}

// Exact equality preserves the deliberate signed-zero and equal-coordinate cases.
#[allow(clippy::float_cmp)]
fn difference_log(a: f64, b: f64) -> f64 {
    if a == b {
        f64::NEG_INFINITY
    } else if a == 0.0 {
        b.abs().ln()
    } else if b == 0.0 {
        a.abs().ln()
    } else if a.is_sign_negative() != b.is_sign_negative() {
        let left = a.abs().ln();
        let right = b.abs().ln();
        let high = left.max(right);
        let low = left.min(right);
        high + (low - high).exp().ln_1p()
    } else {
        (b - a).abs().ln()
    }
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn mul_mat_vec(m: [[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}
pub(super) fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn limits() -> GenerationLimits {
        GenerationLimits::default()
    }

    #[test]
    fn edge_direction_keeps_equal_coordinates_as_positive_zero() {
        let (direction, _) = edge_direction([0.0, 0.0, 0.0], [0.0, 1.0, 0.0])
            .expect("nonzero edge should have a normalized direction");
        assert_eq!(
            direction[0], 0.0,
            "equal x coordinates yield zero x direction"
        );
        assert!(
            !direction[0].is_sign_negative(),
            "equal x coordinates yield positive zero"
        );
        assert_eq!(
            direction[2], 0.0,
            "equal z coordinates yield zero z direction"
        );
        assert!(
            !direction[2].is_sign_negative(),
            "equal z coordinates yield positive zero"
        );
    }

    #[test]
    fn scaled_triangle_normal_rejects_collinear_points() {
        assert!(
            matches!(
                scaled_triangle_normal_and_log_area(
                    [0.0, 0.0, 0.0],
                    [1.0, 0.0, 0.0],
                    [2.0, 0.0, 0.0]
                ),
                Err(Error::InvalidRecipe(_))
            ),
            "collinear points do not define a triangle normal"
        );
    }

    fn graph_with(operation: Operation, id: &str) -> Graph {
        let mut graph = Graph::new(BTreeMap::new(), id);
        graph.nodes.insert(id.into(), operation);
        graph
    }

    fn mesh_with_attributes(
        positions: Vec<[f64; 3]>,
        triangles: Vec<[u32; 3]>,
        normals: Vec<[f64; 3]>,
        uvs: Vec<[f64; 2]>,
    ) -> Mesh {
        let mut mesh = Mesh::new(positions, triangles);
        mesh.normals = normals;
        mesh.uvs = uvs;
        mesh
    }

    fn face_normal(mesh: &Mesh, tri: [u32; 3]) -> [f64; 3] {
        let a = mesh.positions[tri[0] as usize];
        let b = mesh.positions[tri[1] as usize];
        let c = mesh.positions[tri[2] as usize];
        cross(sub(b, a), sub(c, a))
    }

    #[test]
    fn cube_has_closed_outward_winding_and_expected_counts() {
        let mesh = crate::evaluate_graph(&Graph::cube([2.0; 3]), Seed(0), &limits())
            .expect("cube graph evaluation should produce a valid mesh");
        assert_eq!((mesh.positions.len(), mesh.triangles.len()), (8, 12));
        for triangle in &mesh.triangles {
            let center = mesh.positions[triangle[0] as usize];
            let normal = face_normal(&mesh, *triangle);
            assert!(
                normal[0] * center[0] + normal[1] * center[1] + normal[2] * center[2] > 0.0,
                "cube triangle {triangle:?} at {center:?} has inward or degenerate normal {normal:?}"
            );
        }
        let mut edges = BTreeMap::<(u32, u32), usize>::new();
        for [a, b, c] in &mesh.triangles {
            for (u, v) in [(*a, *b), (*b, *c), (*c, *a)] {
                *edges.entry((u.min(v), u.max(v))).or_default() += 1;
            }
        }
        assert!(
            edges.values().all(|count| *count == 2),
            "each edge of a closed cube must belong to exactly two triangles: {edges:?}"
        );
    }

    #[test]
    fn tiny_cube_keeps_finite_unit_normals_and_outward_winding() {
        for size in [1.0e-300, 1.0e-10, 1.0e200, 1.0e300] {
            let mesh = crate::evaluate_graph(&Graph::cube([size; 3]), Seed(0), &limits())
                .expect("tiny or large cube graph evaluation should produce a valid mesh");
            assert_eq!((mesh.positions.len(), mesh.triangles.len()), (8, 12));
            for (vertex, normal) in mesh.normals.iter().enumerate() {
                assert!(
                    normal.iter().all(|component| component.is_finite()),
                    "cube size {size:e}, vertex {vertex}: expected finite normal, got {normal:?}"
                );
                assert!(
                    (norm(*normal) - 1.0).abs() < 1.0e-12,
                    "cube size {size:e}, vertex {vertex}: expected unit normal, got {normal:?} with length {}",
                    norm(*normal)
                );
            }
            for (triangle_index, triangle) in mesh.triangles.iter().enumerate() {
                let vertex = triangle[0] as usize;
                let position = mesh.positions[vertex];
                let normal = mesh.normals[vertex];
                for axis in 0..3 {
                    assert_ne!(
                        normal[axis], 0.0,
                        "cube size {size:e}, triangle {triangle_index} {triangle:?}, vertex {vertex}, axis {axis}: normal {normal:?}"
                    );
                    assert_eq!(
                        normal[axis].is_sign_negative(),
                        position[axis].is_sign_negative(),
                        "cube size {size:e}, triangle {triangle_index} {triangle:?}, vertex {vertex}, axis {axis}: normal {normal:?}, position {position:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn inverse_transpose_normals_survive_extreme_nonzero_scales() {
        let mut recipe = AssetRecipe::cube("anisotropic", [1.0; 3]);
        recipe.objects[0].transform.scale = [1.0e-310, 1.0e308, 1.0e308];
        let scene = evaluate(&recipe, Seed(0), &limits())
            .expect("anisotropic cube evaluation should transform normals successfully");
        for (vertex, normal) in scene.objects[0].mesh.normals.iter().enumerate() {
            assert!(
                normal.iter().all(|component| component.is_finite()),
                "anisotropic cube scale {:?}, vertex {vertex}: expected finite normal, got {normal:?}",
                recipe.objects[0].transform.scale
            );
            assert!(
                (norm(*normal) - 1.0).abs() < 1.0e-12,
                "anisotropic cube scale {:?}, vertex {vertex}: expected unit normal, got {normal:?} with length {}",
                recipe.objects[0].transform.scale,
                norm(*normal)
            );
        }

        let mut recipe = AssetRecipe::cube("axis-normal", [1.0; 3]);
        recipe.objects[0].geometry = GeometrySource::Mesh {
            mesh: mesh_with_attributes(
                vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
                vec![[0, 1, 2]],
                vec![[0.0, 1.0, 0.0]; 3],
                vec![],
            ),
        };
        recipe.objects[0].transform.scale = [1.0e-310, 1.0e308, 1.0e308];
        let scene = evaluate(&recipe, Seed(0), &limits()).expect(
            "anisotropic triangle evaluation should transform supplied normals successfully",
        );
        for (vertex, normal) in scene.objects[0].mesh.normals.iter().enumerate() {
            assert!(
                normal.iter().all(|component| component.is_finite()),
                "anisotropic supplied normal, vertex {vertex}: expected finite normal, got {normal:?}"
            );
            assert!(
                (norm(*normal) - 1.0).abs() < 1.0e-12,
                "anisotropic supplied normal, vertex {vertex}: expected unit normal, got {normal:?} with length {}",
                norm(*normal)
            );
            assert!(
                normal[1] > 1.0 - 1.0e-12,
                "anisotropic supplied normal, vertex {vertex}: expected positive Y direction, got {normal:?}"
            );
        }
    }

    #[test]
    fn triangle_normals_survive_large_offsets_and_tiny_edges() {
        let mut recipe = AssetRecipe::cube("offset-thin", [1.0; 3]);
        recipe.objects[0].geometry = GeometrySource::Mesh {
            mesh: mesh_with_attributes(
                vec![
                    [1.0e308, 0.0, 0.0],
                    [1.0e308, 1.0e-308, 0.0],
                    [1.0e308, 0.0, 1.0e-308],
                ],
                vec![[0, 1, 2]],
                vec![],
                vec![],
            ),
        };
        let scene = evaluate(&recipe, Seed(0), &limits())
            .expect("offset triangle evaluation should produce finite normals");
        for (vertex, normal) in scene.objects[0].mesh.normals.iter().enumerate() {
            assert!(
                normal.iter().all(|component| component.is_finite()),
                "offset-thin triangle, vertex {vertex}: expected finite normal, got {normal:?}"
            );
            assert!(
                (norm(*normal) - 1.0).abs() < 1.0e-12,
                "offset-thin triangle, vertex {vertex}: expected unit normal, got {normal:?} with length {}",
                norm(*normal)
            );
            assert!(
                normal[0] > 1.0 - 1.0e-12,
                "offset-thin triangle, vertex {vertex}: expected positive X direction, got {normal:?}"
            );
        }
    }

    #[test]
    fn triangle_normal_retains_representable_cross_after_direction_rounding() {
        let mut recipe = AssetRecipe::cube("long-thin", [1.0; 3]);
        recipe.objects[0].geometry = GeometrySource::Mesh {
            mesh: mesh_with_attributes(
                vec![[0.0; 3], [1.0e308, 0.0, 0.0], [1.0e308, 1.0e-308, 0.0]],
                vec![[0, 1, 2]],
                vec![],
                vec![],
            ),
        };
        let scene = evaluate(&recipe, Seed(0), &limits())
            .expect("triangle evaluation should preserve its representable cross product");
        for (vertex, normal) in scene.objects[0].mesh.normals.iter().enumerate() {
            assert!(
                normal.iter().all(|component| component.is_finite()),
                "long-thin triangle, vertex {vertex}: expected finite normal, got {normal:?}"
            );
            assert!(
                (norm(*normal) - 1.0).abs() < 1.0e-12,
                "long-thin triangle, vertex {vertex}: expected unit normal, got {normal:?} with length {}",
                norm(*normal)
            );
            assert!(
                normal[2] > 1.0 - 1.0e-12,
                "long-thin triangle, vertex {vertex}: expected positive Z direction, got {normal:?}"
            );
        }
    }

    #[test]
    fn exactly_collinear_triangle_is_still_rejected() {
        let mut recipe = AssetRecipe::cube("collinear", [1.0; 3]);
        recipe.objects[0].geometry = GeometrySource::Mesh {
            mesh: mesh_with_attributes(
                vec![
                    [0.0; 3],
                    [1.0e100, 3.0e100, 7.0e100],
                    [2.0e100, 6.0e100, 14.0e100],
                ],
                vec![[0, 1, 2]],
                vec![],
                vec![],
            ),
        };
        assert!(matches!(
            evaluate(&recipe, Seed(0), &limits()),
            Err(Error::InvalidRecipe(_))
        ));
    }

    #[test]
    fn vertex_normals_remain_area_weighted() {
        let mut recipe = AssetRecipe::cube("area-weighted", [1.0; 3]);
        recipe.objects[0].geometry = GeometrySource::Mesh {
            mesh: mesh_with_attributes(
                vec![
                    [0.0, 0.0, 0.0],
                    [10.0, 0.0, 0.0],
                    [0.0, 10.0, 0.0],
                    [0.0, 1.0, 0.0],
                    [0.0, 0.0, 1.0],
                ],
                vec![[0, 1, 2], [0, 3, 4]],
                vec![],
                vec![],
            ),
        };
        let scene = evaluate(&recipe, Seed(0), &limits())
            .expect("adjacent triangle evaluation should produce area-weighted vertex normals");
        let shared = scene.objects[0].mesh.normals[0];
        assert!(
            shared[2] > 0.99,
            "large-area face should dominate shared vertex normal, got {shared:?}"
        );
        assert!(
            shared[0] < 0.02,
            "small-area face should contribute little to shared vertex normal, got {shared:?}"
        );
    }

    #[test]
    fn grid_subdivisions_are_cells_and_sphere_has_non_degenerate_poles() {
        let grid_mesh = crate::evaluate_graph(
            &graph_with(
                Operation::Grid {
                    size: [2.0, 4.0],
                    subdivisions: [3, 2],
                },
                "g",
            ),
            Seed(0),
            &limits(),
        )
        .expect("grid evaluation should accept subdivisions as cell counts");
        assert_eq!(
            (grid_mesh.positions.len(), grid_mesh.triangles.len()),
            (12, 12)
        );
        let sphere_mesh = crate::evaluate_graph(
            &graph_with(
                Operation::UvSphere {
                    radius: 1.0,
                    segments: 8,
                    rings: 4,
                },
                "s",
            ),
            Seed(0),
            &limits(),
        )
        .expect("sphere evaluation should produce valid pole geometry");
        assert_eq!(
            (sphere_mesh.positions.len(), sphere_mesh.triangles.len()),
            (26, 48)
        );
        for triangle in &sphere_mesh.triangles {
            let n = face_normal(&sphere_mesh, *triangle);
            assert!(
                norm(n) > 1.0e-12,
                "sphere triangle {triangle:?} must have nonzero area, got normal {n:?}"
            );
            let p = sphere_mesh.positions[triangle[0] as usize];
            assert!(
                n[0] * p[0] + n[1] * p[1] + n[2] * p[2] > 0.0,
                "sphere triangle {triangle:?} at {p:?} must face outward, got normal {n:?}"
            );
        }
    }

    #[test]
    fn join_offsets_indexes_without_merging_meshes() {
        let graph = Graph::new(
            BTreeMap::from([
                ("left".into(), Operation::Cube { size: [1.0; 3] }),
                ("right".into(), Operation::Cube { size: [1.0; 3] }),
                (
                    "joined".into(),
                    Operation::Join {
                        inputs: vec!["left".into(), "right".into()],
                    },
                ),
            ]),
            "joined",
        );
        let mesh = crate::evaluate_graph(&graph, Seed(0), &limits())
            .expect("joined graph evaluation should offset indexes without merging meshes");
        assert_eq!((mesh.positions.len(), mesh.triangles.len()), (16, 24));
        assert!(
            mesh.triangles[12..]
                .iter()
                .flatten()
                .all(|index| *index >= 8)
        );

        let repeated = Graph::new(
            BTreeMap::from([
                ("cube".into(), Operation::Cube { size: [1.0; 3] }),
                (
                    "joined".into(),
                    Operation::Join {
                        inputs: vec!["cube".into(), "cube".into()],
                    },
                ),
            ]),
            "joined",
        );
        let repeated_mesh = crate::evaluate_graph(&repeated, Seed(0), &limits())
            .expect("repeated join inputs should evaluate as separate mesh instances");
        assert_eq!(
            (repeated_mesh.positions.len(), repeated_mesh.triangles.len()),
            (16, 24)
        );
    }

    #[test]
    fn join_concatenates_moved_and_shared_inputs_exactly() {
        let nodes = BTreeMap::from([
            (
                "grid".into(),
                Operation::Grid {
                    size: [2.0, 1.0],
                    subdivisions: [3, 2],
                },
            ),
            (
                "sphere".into(),
                Operation::UvSphere {
                    radius: 0.5,
                    segments: 6,
                    rings: 4,
                },
            ),
            ("cube".into(), Operation::Cube { size: [1.0; 3] }),
            (
                "moved".into(),
                Operation::Transform {
                    input: "grid".into(),
                    translation: [0.0, 0.0, 1.0],
                    rotation_xyz: [0.0; 3],
                    scale: [1.0; 3],
                },
            ),
            (
                "joined".into(),
                Operation::Join {
                    inputs: vec![
                        "grid".into(),
                        "sphere".into(),
                        "grid".into(),
                        "moved".into(),
                        "cube".into(),
                    ],
                },
            ),
        ]);
        let part = |id: &str| {
            crate::evaluate_graph(&Graph::new(nodes.clone(), id), Seed(0), &limits())
                .expect("join part evaluates")
        };
        let parts = ["grid", "sphere", "grid", "moved", "cube"].map(part);
        let joined =
            crate::evaluate_graph(&Graph::new(nodes.clone(), "joined"), Seed(0), &limits())
                .expect("join with shared and moved inputs evaluates");

        let mut offset = 0;
        let mut triangles = Vec::new();
        for mesh in &parts {
            triangles.extend(mesh.triangles.iter().map(|t| t.map(|index| index + offset)));
            offset += u32::try_from(mesh.positions.len()).expect("small mesh");
        }
        let concat = |field: fn(&Mesh) -> &Vec<[f64; 3]>| -> Vec<[f64; 3]> {
            parts.iter().flat_map(|mesh| field(mesh).clone()).collect()
        };
        assert_eq!(joined.positions, concat(|mesh| &mesh.positions));
        assert_eq!(joined.triangles, triangles);
        assert!(
            parts
                .iter()
                .all(|mesh| mesh.normals.len() == mesh.positions.len())
        );
        assert_eq!(joined.normals, concat(|mesh| &mesh.normals));
        // UVs survive only when every input has them: the sphere has none.
        assert!(parts[1].uvs.is_empty() && joined.uvs.is_empty());

        let mut uv_nodes = nodes.clone();
        uv_nodes.insert(
            "joined".into(),
            Operation::Join {
                inputs: vec!["grid".into(), "moved".into()],
            },
        );
        let uv_joined = crate::evaluate_graph(&Graph::new(uv_nodes, "joined"), Seed(0), &limits())
            .expect("join of UV-bearing inputs evaluates");
        let uvs: Vec<[f64; 2]> = [&parts[0], &parts[3]]
            .iter()
            .flat_map(|mesh| mesh.uvs.clone())
            .collect();
        assert_eq!(uvs.len(), uv_joined.positions.len());
        assert_eq!(uv_joined.uvs, uvs);
    }

    #[test]
    fn shared_graph_input_is_preserved_for_each_consumer() {
        let graph = Graph::new(
            BTreeMap::from([
                ("source".into(), Operation::Cube { size: [1.0; 3] }),
                (
                    "left".into(),
                    Operation::Transform {
                        input: "source".into(),
                        translation: [2.0, 0.0, 0.0],
                        rotation_xyz: [0.0; 3],
                        scale: [1.0; 3],
                    },
                ),
                (
                    "right".into(),
                    Operation::Transform {
                        input: "source".into(),
                        translation: [-3.0, 0.0, 0.0],
                        rotation_xyz: [0.0; 3],
                        scale: [1.0; 3],
                    },
                ),
                (
                    "joined".into(),
                    Operation::Join {
                        inputs: vec!["left".into(), "right".into()],
                    },
                ),
            ]),
            "joined",
        );

        let mesh = crate::evaluate_graph(&graph, Seed(0), &limits())
            .expect("shared graph inputs should evaluate for each consumer");
        assert_eq!((mesh.positions.len(), mesh.triangles.len()), (16, 24));
        assert_eq!(mesh.positions[0], [1.5, -0.5, -0.5]);
        assert_eq!(mesh.positions[8], [-3.5, -0.5, -0.5]);
        assert!(
            mesh.triangles[..12]
                .iter()
                .flatten()
                .all(|index| *index < 8)
        );
        assert!(
            mesh.triangles[12..]
                .iter()
                .flatten()
                .all(|index| *index >= 8)
        );
    }

    #[test]
    fn negative_scale_flips_winding_and_bakes_bounds() {
        let mut recipe = AssetRecipe::cube("box", [2.0; 3]);
        recipe.objects[0].transform = Transform {
            translation: [1.0, 2.0, 3.0],
            rotation_xyz: [0.0; 3],
            scale: [-2.0, 1.0, 1.0],
        };
        let scene = evaluate(&recipe, Seed(0), &limits())
            .expect("negative-scale cube evaluation should bake winding and bounds");
        let mesh = &scene.objects[0].mesh;
        assert_eq!(mesh.positions[0], [3.0, 1.0, 2.0]);
        for triangle in &mesh.triangles {
            let n = face_normal(mesh, *triangle);
            let p = mesh.positions[triangle[0] as usize];
            assert!(
                n[0] * (p[0] - 1.0) + n[1] * (p[1] - 2.0) + n[2] * (p[2] - 3.0) > 0.0,
                "negative-scale triangle {triangle:?} at {p:?} must face outward from its center, got normal {n:?}"
            );
        }
        let bounds = scene
            .metrics()
            .expect("negative-scale cube scene metrics should be available")
            .bounds
            .expect("negative-scale cube bounds should be available");
        assert_eq!(bounds.min, [-1.0, 1.0, 2.0]);
        assert_eq!(bounds.max, [3.0, 3.0, 4.0]);
    }

    #[test]
    fn tiny_negative_scale_still_flips_winding() {
        let mut recipe = AssetRecipe::cube("tiny", [1.0; 3]);
        recipe.objects[0].transform.scale = [-1.0e-110, 1.0e-110, 1.0e-110];
        let scene = evaluate(&recipe, Seed(0), &limits())
            .expect("tiny negative-scale cube evaluation should preserve winding");
        let mesh = &scene.objects[0].mesh;
        for triangle in &mesh.triangles {
            let normal = face_normal(mesh, *triangle);
            let point = mesh.positions[triangle[0] as usize];
            let axis = (0..3)
                .max_by(|left, right| normal[*left].abs().total_cmp(&normal[*right].abs()))
                .expect("each face normal should have a dominant axis");
            assert_ne!(
                normal[axis], 0.0,
                "tiny-scale triangle {triangle:?} has no normal component on dominant axis {axis}: {normal:?}"
            );
            assert_eq!(
                normal[axis].is_sign_negative(),
                point[axis].is_sign_negative(),
                "tiny-scale triangle {triangle:?} normal {normal:?} disagrees with vertex {point:?} on dominant axis {axis}"
            );
        }
    }

    #[test]
    fn noise_is_repeatable_and_seed_sensitive() {
        let graph = Graph::new(
            BTreeMap::from([
                ("cube".into(), Operation::Cube { size: [2.0; 3] }),
                (
                    "noise".into(),
                    Operation::NoiseDisplace {
                        input: "cube".into(),
                        amplitude: 0.3,
                        frequency: 1.7,
                        seed: 9,
                    },
                ),
            ]),
            "noise",
        );
        let a = crate::evaluate_graph(&graph, Seed(8), &limits())
            .expect("first seeded noise graph evaluation should succeed");
        let b = crate::evaluate_graph(&graph, Seed(8), &limits())
            .expect("replayed seeded noise graph evaluation should succeed");
        let c = crate::evaluate_graph(&graph, Seed(9), &limits())
            .expect("different-seed noise graph evaluation should succeed");
        assert_eq!(a, b);
        assert_ne!(a.positions, c.positions);

        let huge_domain = Graph::new(
            BTreeMap::from([
                ("cube".into(), Operation::Cube { size: [1.0; 3] }),
                (
                    "noise".into(),
                    Operation::NoiseDisplace {
                        input: "cube".into(),
                        amplitude: 0.1,
                        frequency: 1.0e308,
                        seed: 0,
                    },
                ),
            ]),
            "noise",
        );
        assert!(matches!(
            crate::evaluate_graph(&huge_domain, Seed(0), &limits()),
            Err(Error::InvalidRecipe(_))
        ));
    }

    #[test]
    fn rejects_bad_indexes_and_limits_before_mesh_copy() {
        let bad = Mesh::new(vec![[0.0; 3]; 3], vec![[0, 1, 3]]);
        let mut recipe = AssetRecipe::cube("bad", [1.0; 3]);
        recipe.objects[0].geometry = GeometrySource::Mesh { mesh: bad };
        assert!(evaluate(&recipe, Seed(0), &limits()).is_err());
        let mut small = limits();
        small.max_vertices = 7;
        assert!(crate::evaluate_graph(&Graph::cube([1.0; 3]), Seed(0), &small).is_err());

        let degenerate = Mesh::new(vec![[0.0; 3], [1.0; 3], [2.0; 3]], vec![[0, 1, 2]]);
        let mut recipe = AssetRecipe::cube("degenerate", [1.0; 3]);
        recipe.objects[0].geometry = GeometrySource::Mesh { mesh: degenerate };
        assert!(matches!(
            evaluate(&recipe, Seed(0), &limits()),
            Err(Error::InvalidRecipe(_))
        ));
    }

    #[test]
    fn rejects_float_overflow_and_skips_unreachable_large_geometry() {
        let mut overflow = AssetRecipe::cube("overflow", [1.0e308, 1.0, 1.0]);
        overflow.objects[0].transform.scale = [1.0e308, 1.0, 1.0];
        assert!(matches!(
            evaluate(&overflow, Seed(0), &limits()),
            Err(Error::InvalidRecipe(_))
        ));

        let mut graph = Graph::cube([1.0; 3]);
        graph.nodes.insert(
            "unused".into(),
            Operation::Grid {
                size: [1.0; 2],
                subdivisions: [100_000, 100_000],
            },
        );
        let mesh = crate::evaluate_graph(&graph, Seed(0), &limits())
            .expect("reachable small grid should evaluate despite unreachable oversized grid");
        assert_eq!((mesh.positions.len(), mesh.triangles.len()), (8, 12));
    }

    #[test]
    fn check_every_checks_only_multiples_of_the_interval() {
        let token = CancellationToken::new();
        token.cancel();
        for index in [0, 256, 512] {
            assert!(matches!(
                check_every(index, 256, Some(&token)),
                Err(Error::Cancelled)
            ));
        }
        for index in [1, 255, 257] {
            assert!(check_every(index, 256, Some(&token)).is_ok());
        }
        assert!(check_every(0, 256, None).is_ok());
        assert!(check_every(0, 256, Some(&CancellationToken::new())).is_ok());
    }

    #[test]
    fn generation_checks_pre_cancelled_request_and_rejects_imports() {
        let generator = NativeGenerator::new();
        let recipe = AssetRecipe::cube("cube", [1.0; 3]);
        let cancelled = CancellationToken::new();
        cancelled.cancel();
        let formats = [];
        let generation_limits = limits();
        let request = GenerationRequest::new(
            &recipe,
            Path::new("."),
            &formats,
            Seed(0),
            &generation_limits,
            &cancelled,
        );
        assert!(matches!(
            generator.generate(&request),
            Err(Error::Cancelled)
        ));
        let mut imported = recipe;
        imported.objects[0].geometry = GeometrySource::Import {
            path: "missing.obj".into(),
        };
        assert!(matches!(
            evaluate(&imported, Seed(0), &limits()),
            Err(Error::Unsupported(_))
        ));
    }

    #[test]
    fn analysis_matches_evaluation_for_asymmetric_mesh_and_terrain() {
        let mut asymmetric = AssetRecipe::cube("asymmetric", [2.0, 3.0, 5.0]);
        asymmetric.objects[0].transform = Transform {
            translation: [4.0, -2.0, 1.5],
            rotation_xyz: [0.2, -0.4, 0.7],
            scale: [-1.5, 0.75, 2.0],
        };
        let mut mesh_recipe = AssetRecipe::cube("asymmetric-mesh", [1.0; 3]);
        mesh_recipe.objects[0].geometry = GeometrySource::Mesh {
            mesh: Mesh::new(
                vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 3.0, 1.0]],
                vec![[0, 1, 2]],
            ),
        };
        let terrain_graph = Graph::new(
            BTreeMap::from([
                (
                    "terrain".into(),
                    Operation::Grid {
                        size: [8.0, 6.0],
                        subdivisions: [7, 5],
                    },
                ),
                (
                    "detail".into(),
                    Operation::NoiseDisplace {
                        input: "terrain".into(),
                        amplitude: 0.2,
                        frequency: 1.25,
                        seed: 31,
                    },
                ),
            ]),
            "detail",
        );
        let mut terrain = AssetRecipe::cube("terrain", [1.0; 3]);
        terrain.objects[0].geometry = GeometrySource::Graph {
            graph: terrain_graph,
        };
        let seed = Seed(47);

        for recipe in [asymmetric, mesh_recipe, terrain] {
            let report = analyze(&recipe, seed, &limits()).expect(
                "native analysis should evaluate each cube, mesh, and terrain recipe fixture",
            );
            assert_eq!(report.schema_version, 1);
            assert_eq!(
                report.recipe_hash,
                recipe
                    .canonical_hash()
                    .expect("recipe canonical hashing should succeed for the analysis fixture")
            );
            assert_eq!(report.generator, NativeGenerator.descriptor());
            assert_eq!(report.seed, seed);
            assert_eq!(
                report.metrics,
                evaluate(&recipe, seed, &limits())
                    .expect("native evaluation should succeed for the analysis fixture")
                    .metrics()
                    .expect("evaluated scene metrics should be available for analysis comparison")
            );
        }
    }

    #[test]
    fn analysis_report_is_deterministic_for_replayed_seed() {
        let mut recipe = AssetRecipe::cube("seeded", [2.0; 3]);
        recipe.objects[0].geometry = GeometrySource::Graph {
            graph: Graph::new(
                BTreeMap::from([
                    ("cube".into(), Operation::Cube { size: [2.0; 3] }),
                    (
                        "noise".into(),
                        Operation::NoiseDisplace {
                            input: "cube".into(),
                            amplitude: 0.2,
                            frequency: 1.5,
                            seed: 9,
                        },
                    ),
                ]),
                "noise",
            ),
        };
        let first = analyze(&recipe, Seed(17), &limits())
            .expect("first seeded native analysis should succeed");
        let replay = analyze(&recipe, Seed(17), &limits())
            .expect("replayed seeded native analysis should succeed");
        let other_seed = analyze(&recipe, Seed(18), &limits())
            .expect("different-seed native analysis should succeed");
        assert_eq!(first, replay);
        assert_ne!(first.seed, other_seed.seed);
        assert_ne!(first.metrics, other_seed.metrics);
        let serialized =
            serde_json::to_vec(&first).expect("native analysis report should serialize to JSON");
        assert_eq!(
            serde_json::from_slice::<NativeAnalysis>(&serialized)
                .expect("serialized native analysis report should deserialize"),
            first
        );
    }

    #[test]
    fn cancellable_analysis_rejects_pre_cancelled_work_and_matches_generation() {
        let recipe = AssetRecipe::cube("analysis", [2.0, 3.0, 4.0]);
        let cancellation = CancellationToken::new();
        cancellation.cancel();
        assert!(matches!(
            analyze_cancellable(&recipe, Seed(3), &limits(), &cancellation),
            Err(Error::Cancelled)
        ));

        let cancellation = CancellationToken::new();
        let report = analyze_cancellable(&recipe, Seed(3), &limits(), &cancellation)
            .expect("analysis should succeed with a fresh cancellation token");
        let generator = NativeGenerator::new();
        let formats = [];
        let output = tempfile::tempdir()
            .expect("analysis comparison should create a temporary output directory");
        let generation_limits = limits();
        let cancellation = CancellationToken::new();
        let generated = generator
            .generate(&GenerationRequest::new(
                &recipe,
                output.path(),
                &formats,
                Seed(3),
                &generation_limits,
                &cancellation,
            ))
            .expect("native generation should succeed for analysis comparison");
        assert_eq!(report.metrics, generated.metrics);
        assert_eq!(
            fs::read_dir(output.path())
                .expect("analysis comparison output directory should be readable")
                .count(),
            0
        );
    }

    #[test]
    fn analysis_rejects_backend_import_and_geometry_limits() {
        let mut recipe = AssetRecipe::cube("unsupported", [1.0; 3]);
        recipe.generator = "blender".into();
        assert!(matches!(
            analyze(&recipe, Seed(0), &limits()),
            Err(Error::Unsupported(_))
        ));

        let mut recipe = AssetRecipe::cube("import", [1.0; 3]);
        recipe.objects[0].geometry = GeometrySource::Import {
            path: "missing.obj".into(),
        };
        assert!(matches!(
            analyze(&recipe, Seed(0), &limits()),
            Err(Error::Unsupported(_))
        ));

        let mut small_limits = limits();
        small_limits.max_vertices = 7;
        let recipe = AssetRecipe::cube("limited", [1.0; 3]);
        let error = analyze(&recipe, Seed(0), &small_limits)
            .expect_err("cube analysis must reject the vertex limit");
        assert!(
            matches!(
                &error,
                Error::Graph(simforge_graph::GraphError::TooManyVertices {
                    actual: 8,
                    limit: 7
                })
            ),
            "unexpected analysis error: {error:?}"
        );
    }

    #[test]
    fn generation_passes_artifact_budget_to_exporter() {
        let generator = NativeGenerator::new();
        let recipe = AssetRecipe::cube("cube", [1.0; 3]);
        let mut small_limits = limits();
        small_limits.max_artifact_bytes = 1;
        let cancellation = CancellationToken::new();
        let directory = tempfile::tempdir()
            .expect("artifact-budget test should create a temporary output directory");
        let formats = [OutputFormat::Obj];
        let request = GenerationRequest::new(
            &recipe,
            directory.path(),
            &formats,
            Seed(0),
            &small_limits,
            &cancellation,
        );
        assert!(matches!(
            generator.generate(&request),
            Err(Error::InvalidRecipe(_))
        ));
    }

    #[test]
    fn artifact_bytes_counts_files_and_rejects_non_file_outputs() {
        let recipe = AssetRecipe::cube("artifacts", [1.0; 3]);
        let cancellation = CancellationToken::new();
        let generation_limits = limits();
        let directory = tempfile::tempdir()
            .expect("artifact accounting test should create a temporary output directory");
        fs::write(directory.path().join("first.obj"), b"123")
            .expect("first test artifact should be writable");
        fs::write(directory.path().join("second.mtl"), b"45678")
            .expect("second test artifact should be writable");
        let formats = [OutputFormat::Obj];
        let request = GenerationRequest::new(
            &recipe,
            directory.path(),
            &formats,
            Seed(0),
            &generation_limits,
            &cancellation,
        );

        let files = [
            ProducedArtifact::new("first.obj", OutputFormat::Obj),
            ProducedArtifact::new("second.mtl", OutputFormat::Obj),
        ];
        assert_eq!(
            artifact_bytes(&request, &files).expect("declared regular artifacts should be counted"),
            8,
            "artifact accounting sums bytes across all declared files"
        );

        fs::create_dir(directory.path().join("directory.obj"))
            .expect("non-file artifact fixture directory should be creatable");
        let non_file = [ProducedArtifact::new("directory.obj", OutputFormat::Obj)];
        assert!(
            matches!(artifact_bytes(&request, &non_file), Err(Error::Backend(_))),
            "artifact accounting rejects directories"
        );
    }
}
