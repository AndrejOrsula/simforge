//! Deterministic native geometry evaluation and asset generation.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
};

use serde::{Deserialize, Serialize};
use simforge_core::{
    AssetRecipe, CancellationToken, Error, ExecutionModel, GenerationLimits, GenerationOutput,
    GenerationRequest, Generator, GeneratorDescriptor, GeometrySource, GeometryStats, Mesh,
    MeshObject, OutputFormat, Result, Scene, Seed, Transform,
};
use simforge_format::ExportOptions;
use simforge_graph::{Graph, Operation};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const NATIVE_EXTENSIONS: &[String] = &[];

/// Bounded geometry metrics and canonical recipe identity from native evaluation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeAnalysis {
    pub schema_version: u32,
    pub recipe_hash: String,
    pub generator: GeneratorDescriptor,
    pub seed: Seed,
    pub metrics: GeometryStats,
}

/// Portable CPU geometry generator. Geometry and final object transforms are baked into the scene.
#[derive(Clone, Copy, Debug, Default)]
pub struct NativeGenerator;

impl NativeGenerator {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl Generator for NativeGenerator {
    fn descriptor(&self) -> GeneratorDescriptor {
        GeneratorDescriptor {
            id: "native".into(),
            version: VERSION.into(),
            formats: vec![
                OutputFormat::Obj,
                OutputFormat::Stl,
                OutputFormat::Ply,
                OutputFormat::Glb,
                OutputFormat::Gltf,
                OutputFormat::Sdf,
            ],
            execution: ExecutionModel::InProcess,
        }
    }

    #[allow(clippy::unnecessary_debug_formatting)] // Preserve quoted paths in backend errors.
    fn generate(&self, request: &GenerationRequest<'_>) -> Result<GenerationOutput> {
        request.cancellation.check()?;
        let recipe = request.recipe;
        validate_native_recipe(recipe, request.limits)?;
        let supported = self.descriptor().formats;
        for format in request.formats {
            if !supported.contains(format) {
                return Err(Error::Unsupported(format!(
                    "native generator does not export {format:?}"
                )));
            }
        }

        let (scene, metrics) = evaluate_native_scene(
            recipe,
            request.seed,
            request.limits,
            Some(request.cancellation),
        )?;
        let mut artifacts = Vec::new();
        let mut remaining_bytes = request.limits.max_artifact_bytes;
        for format in request.formats {
            request.cancellation.check()?;
            let options = ExportOptions {
                max_bytes: remaining_bytes,
                cancellation: request.cancellation.clone(),
            };
            let produced = simforge_format::export_scene_with_options(
                &scene,
                *format,
                request.output_dir,
                &recipe.name,
                &options,
            )?;
            let mut used_bytes = 0_u64;
            for artifact in &produced {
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
            remaining_bytes = remaining_bytes.checked_sub(used_bytes).ok_or_else(|| {
                Error::InvalidRecipe("generated artifacts exceed byte limit".into())
            })?;
            artifacts.extend(produced);
        }
        Ok(GenerationOutput {
            artifacts,
            metrics,
            metadata: recipe.metadata.clone(),
        })
    }
}

/// Evaluate a recipe into a scene using deterministic streams derived from `seed`.
///
/// # Errors
///
/// Returns an error when validation, backend, graph, mesh, or generation-limit checks fail.
pub fn evaluate(recipe: &AssetRecipe, seed: Seed, limits: &GenerationLimits) -> Result<Scene> {
    validate_native_recipe(recipe, limits)?;
    evaluate_native_scene(recipe, seed, limits, None).map(|(scene, _)| scene)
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
    let mut total_vertices = 0_usize;
    let mut total_triangles = 0_usize;
    for (index, object) in recipe.objects.iter().enumerate() {
        if let Some(token) = cancellation {
            token.check()?;
        }
        let geometry = match &object.geometry {
            GeometrySource::Graph { graph } => evaluate_graph_inner(
                graph,
                seed.derive("object", index as u64),
                limits,
                cancellation,
            )?,
            GeometrySource::Mesh { mesh } => checked_mesh_clone(mesh, limits, cancellation)?,
            GeometrySource::Import { path } => {
                return Err(Error::Unsupported(format!(
                    "native generator does not import {path:?}"
                )));
            }
        };
        let mesh = transform_mesh(geometry, &object.transform, cancellation)?;
        enforce_mesh_limits(&mesh, limits)?;
        total_vertices = total_vertices
            .checked_add(mesh.positions.len())
            .ok_or_else(|| Error::InvalidRecipe("scene vertex count overflow".into()))?;
        total_triangles = total_triangles
            .checked_add(mesh.triangles.len())
            .ok_or_else(|| Error::InvalidRecipe("scene triangle count overflow".into()))?;
        if total_vertices > limits.max_vertices || total_triangles > limits.max_triangles {
            return Err(Error::InvalidRecipe(
                "scene geometry exceeds generation limits".into(),
            ));
        }
        let material = object
            .material
            .as_ref()
            .and_then(|name| recipe.materials.get(name))
            .copied();
        scene.objects.push(MeshObject {
            name: object.name.clone(),
            mesh,
            material,
        });
    }
    let metrics = scene.validate()?;
    if metrics.vertices > limits.max_vertices || metrics.triangles > limits.max_triangles {
        return Err(Error::InvalidRecipe(
            "scene geometry exceeds generation limits".into(),
        ));
    }
    Ok((scene, metrics))
}

/// Evaluate a validated graph using deterministic streams derived from `seed`.
///
/// # Errors
///
/// Returns an error when graph validation, geometry evaluation, or generation-limit checks fail.
pub fn evaluate_graph(graph: &Graph, seed: Seed, limits: &GenerationLimits) -> Result<Mesh> {
    evaluate_graph_inner(graph, seed, limits, None)
}

/// Evaluate the graph in a recipe object, preserving the public graph evaluation seam.
///
/// # Errors
///
/// Returns an error when recipe or graph validation fails, the object index is invalid,
/// or the selected object does not contain graph geometry.
pub fn evaluate_recipe_graph(
    recipe: &AssetRecipe,
    object_index: usize,
    seed: Seed,
    limits: &GenerationLimits,
) -> Result<Mesh> {
    recipe.validate(limits)?;
    let object = recipe.objects.get(object_index).ok_or_else(|| {
        Error::InvalidRecipe(format!("object index {object_index} is out of bounds"))
    })?;
    let GeometrySource::Graph { graph } = &object.geometry else {
        return Err(Error::InvalidRecipe(format!(
            "object {:?} does not contain a graph",
            object.name
        )));
    };
    evaluate_graph_inner(
        graph,
        seed.derive("object", object_index as u64),
        limits,
        None,
    )
}

#[allow(clippy::too_many_lines)] // Keep topological evaluation and mesh lifetime accounting together.
fn evaluate_graph_inner(
    graph: &Graph,
    seed: Seed,
    limits: &GenerationLimits,
    cancellation: Option<&CancellationToken>,
) -> Result<Mesh> {
    let graph_limits = simforge_graph::GraphLimits {
        max_nodes: limits.graph.max_nodes,
        max_edges: limits.graph.max_edges,
        max_depth: limits.graph.max_depth,
        max_vertices: limits.graph.max_vertices.min(limits.max_vertices),
        max_triangles: limits.graph.max_triangles.min(limits.max_triangles),
    };
    let analysis = graph.validate(&graph_limits)?;
    let mut reachable = BTreeSet::new();
    let mut pending = vec![graph.output.as_str()];
    while let Some(id) = pending.pop() {
        if !reachable.insert(id) {
            continue;
        }
        match graph
            .nodes
            .get(id)
            .ok_or_else(|| Error::InvalidRecipe(format!("missing graph node {id:?}")))?
        {
            Operation::Transform { input, .. } | Operation::NoiseDisplace { input, .. } => {
                pending.push(input);
            }
            Operation::Join { inputs } => pending.extend(inputs.iter().map(String::as_str)),
            Operation::Cube { .. } | Operation::Grid { .. } | Operation::UvSphere { .. } => {}
        }
    }
    let mut remaining_users = BTreeMap::<&str, usize>::new();
    for id in &reachable {
        let operation = graph
            .nodes
            .get(*id)
            .ok_or_else(|| Error::InvalidRecipe(format!("missing graph node {id:?}")))?;
        let inputs: Vec<&str> = match operation {
            Operation::Transform { input, .. } | Operation::NoiseDisplace { input, .. } => {
                vec![input]
            }
            Operation::Join { inputs } => inputs.iter().map(String::as_str).collect(),
            Operation::Cube { .. } | Operation::Grid { .. } | Operation::UvSphere { .. } => {
                Vec::new()
            }
        };
        for input in inputs {
            let count = remaining_users.entry(input).or_default();
            *count = count
                .checked_add(1)
                .ok_or_else(|| Error::InvalidRecipe("graph input count overflow".into()))?;
        }
    }
    let mut outputs = BTreeMap::<&str, Mesh>::new();
    for id in &analysis.order {
        if !reachable.contains(id.as_str()) {
            continue;
        }
        if let Some(token) = cancellation {
            token.check()?;
        }
        let operation = graph
            .nodes
            .get(id)
            .ok_or_else(|| Error::InvalidRecipe(format!("validated graph lost node {id:?}")))?;
        let consumed_inputs: Vec<&str> = match operation {
            Operation::Transform { input, .. } | Operation::NoiseDisplace { input, .. } => {
                vec![input]
            }
            Operation::Join { inputs } => inputs.iter().map(String::as_str).collect(),
            Operation::Cube { .. } | Operation::Grid { .. } | Operation::UvSphere { .. } => {
                Vec::new()
            }
        };
        let mesh = match operation {
            Operation::Cube { size } => cube(*size, cancellation)?,
            Operation::Grid { size, subdivisions } => grid(*size, *subdivisions, cancellation)?,
            Operation::UvSphere {
                radius,
                segments,
                rings,
            } => sphere(*radius, *segments, *rings, cancellation)?,
            Operation::Transform {
                input,
                translation,
                rotation_xyz,
                scale,
            } => {
                let source = take_input_mesh(
                    input,
                    id,
                    &mut outputs,
                    &graph.output,
                    remaining_users.get(input.as_str()) == Some(&1),
                )?;
                transform_mesh(
                    source,
                    &Transform {
                        translation: *translation,
                        rotation_xyz: *rotation_xyz,
                        scale: *scale,
                    },
                    cancellation,
                )?
            }
            Operation::Join { inputs } => join(
                inputs,
                &mut outputs,
                id,
                &graph.output,
                &remaining_users,
                limits,
                cancellation,
            )?,
            Operation::NoiseDisplace {
                input,
                amplitude,
                frequency,
                seed: operation_seed,
            } => {
                let source = take_input_mesh(
                    input,
                    id,
                    &mut outputs,
                    &graph.output,
                    remaining_users.get(input.as_str()) == Some(&1),
                )?;
                noise_displace(
                    source,
                    *amplitude,
                    *frequency,
                    seed.derive(id, *operation_seed),
                    cancellation,
                )?
            }
        };
        enforce_mesh_limits(&mesh, limits)?;
        outputs.insert(id.as_str(), mesh);
        for input in consumed_inputs {
            let remaining = remaining_users.get_mut(input).ok_or_else(|| {
                Error::InvalidRecipe(format!("missing graph input accounting for {input:?}"))
            })?;
            *remaining = remaining.checked_sub(1).ok_or_else(|| {
                Error::InvalidRecipe(format!("graph input accounting underflow for {input:?}"))
            })?;
            if *remaining == 0 && input != graph.output {
                outputs.remove(input);
            }
        }
    }
    outputs.remove(graph.output.as_str()).ok_or_else(|| {
        Error::InvalidRecipe(format!("missing evaluated graph output {:?}", graph.output))
    })
}

fn cube(size: [f64; 3], cancellation: Option<&CancellationToken>) -> Result<Mesh> {
    let [x, y, z] = size.map(|v| v * 0.5);
    let positions = vec![
        [-x, -y, -z],
        [x, -y, -z],
        [x, y, -z],
        [-x, y, -z],
        [-x, -y, z],
        [x, -y, z],
        [x, y, z],
        [-x, y, z],
    ];
    // Each quad is counter-clockwise when viewed from outside.
    let quads = [
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [1, 2, 6, 5],
        [2, 3, 7, 6],
        [3, 0, 4, 7],
    ];
    let mut triangles = Vec::with_capacity(12);
    for [a, b, c, d] in quads {
        triangles.push([a, b, c]);
        triangles.push([a, c, d]);
    }
    mesh_with_normals(positions, triangles, vec![], vec![], cancellation)
}

// Counts and indices are bounded by the u32 index check before these exact f64 casts.
#[allow(clippy::cast_precision_loss)]
fn grid(size: [f64; 2], cells: [u32; 2], cancellation: Option<&CancellationToken>) -> Result<Mesh> {
    let [cx, cy] = cells.map(|v| v as usize);
    let nx = cx
        .checked_add(1)
        .ok_or_else(|| Error::InvalidRecipe("grid vertex count overflow".into()))?;
    let ny = cy
        .checked_add(1)
        .ok_or_else(|| Error::InvalidRecipe("grid vertex count overflow".into()))?;
    let count = nx
        .checked_mul(ny)
        .ok_or_else(|| Error::InvalidRecipe("grid vertex count overflow".into()))?;
    u32_index(count)?;
    let tri_count = cx
        .checked_mul(cy)
        .and_then(|v| v.checked_mul(2))
        .ok_or_else(|| Error::InvalidRecipe("grid triangle count overflow".into()))?;
    let mut positions = Vec::with_capacity(count);
    for iy in 0..ny {
        if iy % 256 == 0
            && let Some(token) = cancellation
        {
            token.check()?;
        }
        let y = (iy as f64 / cy as f64 - 0.5) * size[1];
        for ix in 0..nx {
            let x = (ix as f64 / cx as f64 - 0.5) * size[0];
            positions.push([x, y, 0.0]);
        }
    }
    let mut triangles = Vec::with_capacity(tri_count);
    for iy in 0..cy {
        if iy % 256 == 0
            && let Some(token) = cancellation
        {
            token.check()?;
        }
        for ix in 0..cx {
            let a = u32_index(iy * nx + ix)?;
            let b = a + 1;
            let d = u32_index((iy + 1) * nx + ix)?;
            let c = d + 1;
            triangles.push([a, b, c]);
            triangles.push([a, c, d]);
        }
    }
    let uvs = positions
        .iter()
        .map(|p| [p[0] / size[0] + 0.5, p[1] / size[1] + 0.5])
        .collect();
    mesh_with_normals(positions, triangles, vec![], uvs, cancellation)
}

// u32 geometry limits keep the integer-to-f64 conversions within exact integer range.
#[allow(clippy::cast_precision_loss)]
fn sphere(
    radius: f64,
    segments: u32,
    rings: u32,
    cancellation: Option<&CancellationToken>,
) -> Result<Mesh> {
    let seg = segments as usize;
    let intervals = rings as usize;
    let body_rows = intervals - 1;
    let body_count = seg
        .checked_mul(body_rows)
        .ok_or_else(|| Error::InvalidRecipe("sphere vertex count overflow".into()))?;
    let count = body_count
        .checked_add(2)
        .ok_or_else(|| Error::InvalidRecipe("sphere vertex count overflow".into()))?;
    u32_index(count)?;
    let mut positions = Vec::with_capacity(count);
    positions.push([0.0, 0.0, radius]);
    for row in 1..intervals {
        if row % 256 == 0
            && let Some(token) = cancellation
        {
            token.check()?;
        }
        let theta = std::f64::consts::PI * row as f64 / intervals as f64;
        let (sin_t, cos_t) = theta.sin_cos();
        for col in 0..seg {
            let phi = std::f64::consts::TAU * col as f64 / seg as f64;
            let (sin_p, cos_p) = phi.sin_cos();
            positions.push([
                radius * sin_t * cos_p,
                radius * sin_t * sin_p,
                radius * cos_t,
            ]);
        }
    }
    let bottom = u32_index(positions.len())?;
    positions.push([0.0, 0.0, -radius]);
    let triangle_count = seg
        .checked_mul(body_rows)
        .and_then(|n| n.checked_mul(2))
        .ok_or_else(|| Error::InvalidRecipe("sphere triangle count overflow".into()))?;
    let mut triangles = Vec::with_capacity(triangle_count);
    let row = |r: usize, c: usize| -> Result<u32> { u32_index(1 + r * seg + c % seg) };
    for col in 0..seg {
        let next = (col + 1) % seg;
        triangles.push([0, row(0, col)?, row(0, next)?]);
    }
    for r in 0..body_rows.saturating_sub(1) {
        if r % 256 == 0
            && let Some(token) = cancellation
        {
            token.check()?;
        }
        for col in 0..seg {
            let next = (col + 1) % seg;
            let a = row(r, col)?;
            let b = row(r, next)?;
            let c = row(r + 1, next)?;
            let d = row(r + 1, col)?;
            triangles.push([a, d, c]);
            triangles.push([a, c, b]);
        }
    }
    for col in 0..seg {
        let next = (col + 1) % seg;
        triangles.push([row(body_rows - 1, col)?, bottom, row(body_rows - 1, next)?]);
    }
    let mut normals = Vec::with_capacity(positions.len());
    for (index, position) in positions.iter().enumerate() {
        if index % 4096 == 0
            && let Some(token) = cancellation
        {
            token.check()?;
        }
        normals.push(normalize(*position)?);
    }
    Ok(Mesh {
        positions,
        triangles,
        normals,
        uvs: vec![],
    })
}

fn join(
    inputs: &[String],
    outputs: &mut BTreeMap<&str, Mesh>,
    output_id: &str,
    graph_output: &str,
    remaining_users: &BTreeMap<&str, usize>,
    limits: &GenerationLimits,
    cancellation: Option<&CancellationToken>,
) -> Result<Mesh> {
    let mut local_counts = BTreeMap::<&str, usize>::new();
    for input in inputs {
        *local_counts.entry(input).or_default() += 1;
    }
    let mut local_remaining = local_counts.clone();
    let mut meshes = Vec::with_capacity(inputs.len());
    for input in inputs {
        if let Some(token) = cancellation {
            token.check()?;
        }
        let remaining_in_join = local_remaining.get_mut(input.as_str()).ok_or_else(|| {
            Error::InvalidRecipe(format!("missing join input accounting for {input:?}"))
        })?;
        let can_move = remaining_users.get(input.as_str()) == local_counts.get(input.as_str())
            && *remaining_in_join == 1;
        meshes.push(take_input_mesh(
            input,
            output_id,
            outputs,
            graph_output,
            can_move,
        )?);
        *remaining_in_join -= 1;
    }
    join_owned(meshes, limits, cancellation)
}

fn take_input_mesh(
    input: &str,
    consumer: &str,
    outputs: &mut BTreeMap<&str, Mesh>,
    graph_output: &str,
    can_move: bool,
) -> Result<Mesh> {
    if can_move && input != graph_output {
        outputs.remove(input).ok_or_else(|| {
            Error::InvalidRecipe(format!(
                "missing evaluated graph input {input:?} for {consumer:?}"
            ))
        })
    } else {
        outputs.get(input).cloned().ok_or_else(|| {
            Error::InvalidRecipe(format!(
                "missing evaluated graph input {input:?} for {consumer:?}"
            ))
        })
    }
}

fn join_owned(
    meshes: Vec<Mesh>,
    limits: &GenerationLimits,
    cancellation: Option<&CancellationToken>,
) -> Result<Mesh> {
    let (vertices, triangles) = meshes.iter().try_fold((0usize, 0usize), |acc, mesh| {
        Ok::<_, Error>((
            acc.0
                .checked_add(mesh.positions.len())
                .ok_or_else(|| Error::InvalidRecipe("join vertex count overflow".into()))?,
            acc.1
                .checked_add(mesh.triangles.len())
                .ok_or_else(|| Error::InvalidRecipe("join triangle count overflow".into()))?,
        ))
    })?;
    if vertices > limits.max_vertices || triangles > limits.max_triangles {
        return Err(Error::InvalidRecipe(
            "join exceeds generation limits".into(),
        ));
    }
    u32_index(vertices)?;
    let mut meshes = meshes.into_iter();
    let mut result = meshes
        .next()
        .ok_or_else(|| Error::InvalidRecipe("cannot join no meshes".into()))?;
    let mut all_normals = result.normals.len() == result.positions.len();
    let mut all_uvs = result.uvs.len() == result.positions.len();
    for mesh in meshes {
        if let Some(token) = cancellation {
            token.check()?;
        }
        let offset = u32_index(result.positions.len())?;
        let source_vertex_count = mesh.positions.len();
        result.positions.extend(mesh.positions);
        if mesh.normals.len() == source_vertex_count {
            result.normals.extend(mesh.normals);
        } else {
            all_normals = false;
        }
        if mesh.uvs.len() == source_vertex_count {
            result.uvs.extend(mesh.uvs);
        } else {
            all_uvs = false;
        }
        for (index, tri) in mesh.triangles.into_iter().enumerate() {
            if index % 4096 == 0
                && let Some(token) = cancellation
            {
                token.check()?;
            }
            result.triangles.push([
                tri[0]
                    .checked_add(offset)
                    .ok_or_else(|| Error::InvalidRecipe("join index overflow".into()))?,
                tri[1]
                    .checked_add(offset)
                    .ok_or_else(|| Error::InvalidRecipe("join index overflow".into()))?,
                tri[2]
                    .checked_add(offset)
                    .ok_or_else(|| Error::InvalidRecipe("join index overflow".into()))?,
            ]);
        }
    }
    if !all_normals {
        result.normals.clear();
    }
    if !all_uvs {
        result.uvs.clear();
    }
    if result.triangles.len() != triangles || result.positions.len() != vertices {
        return Err(Error::InvalidRecipe("join output count mismatch".into()));
    }
    if result.normals.is_empty() {
        result.normals = vertex_normals(&result.positions, &result.triangles, cancellation)?;
    }
    Ok(result)
}

fn transform_mesh(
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
    for (index, point) in mesh.positions.iter_mut().enumerate() {
        if index % 4096 == 0
            && let Some(token) = cancellation
        {
            token.check()?;
        }
        let p = [point[0] * sx, point[1] * sy, point[2] * sz];
        *point = add(mul_mat_vec(matrix, p), transform.translation);
        if point.iter().any(|v| !v.is_finite()) {
            return Err(Error::InvalidRecipe(
                "transform produced nonfinite position".into(),
            ));
        }
    }
    if mesh.normals.len() == mesh.positions.len() && !mesh.normals.is_empty() {
        for (index, normal) in mesh.normals.iter_mut().enumerate() {
            if index % 4096 == 0
                && let Some(token) = cancellation
            {
                token.check()?;
            }
            let n = inverse_scale_normal(*normal, [sx, sy, sz])?;
            *normal = normalize(mul_mat_vec(matrix, n))?;
        }
    }
    let reflected = sx.is_sign_negative() ^ sy.is_sign_negative() ^ sz.is_sign_negative();
    if reflected {
        for (index, tri) in mesh.triangles.iter_mut().enumerate() {
            if index % 4096 == 0
                && let Some(token) = cancellation
            {
                token.check()?;
            }
            tri.swap(1, 2);
        }
    }
    Ok(mesh)
}

fn noise_displace(
    mut mesh: Mesh,
    amplitude: f64,
    frequency: f64,
    seed: Seed,
    cancellation: Option<&CancellationToken>,
) -> Result<Mesh> {
    if mesh.normals.len() != mesh.positions.len() {
        mesh.normals = vertex_normals(&mesh.positions, &mesh.triangles, cancellation)?;
    }
    for i in 0..mesh.positions.len() {
        if i % 4096 == 0
            && let Some(token) = cancellation
        {
            token.check()?;
        }
        let p = mesh.positions[i];
        let domain = [p[0] * frequency, p[1] * frequency, p[2] * frequency];
        if domain.iter().any(|v| !v.is_finite()) {
            return Err(Error::InvalidRecipe(
                "noise domain exceeds finite range".into(),
            ));
        }
        let sample = coherent_noise(domain, seed)?;
        let distance = amplitude * sample;
        for axis in 0..3 {
            mesh.positions[i][axis] += mesh.normals[i][axis] * distance;
        }
        if mesh.positions[i].iter().any(|v| !v.is_finite()) {
            return Err(Error::InvalidRecipe(
                "noise displacement produced nonfinite position".into(),
            ));
        }
    }
    mesh.normals = vertex_normals(&mesh.positions, &mesh.triangles, cancellation)?;
    Ok(mesh)
}

// Explicitly bounded lattice conversions preserve the existing noise coordinates.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap
)]
fn coherent_noise(p: [f64; 3], seed: Seed) -> Result<f64> {
    let min_lattice = i64::MIN as f64;
    let max_lattice = i64::MAX as f64;
    if p.iter()
        .any(|value| *value < min_lattice || *value >= max_lattice)
    {
        return Err(Error::InvalidRecipe(
            "noise domain exceeds supported lattice range".into(),
        ));
    }
    let cell = p.map(|v| v.floor() as i64);
    let f = [
        p[0] - cell[0] as f64,
        p[1] - cell[1] as f64,
        p[2] - cell[2] as f64,
    ];
    let s = f.map(|v| v * v * (3.0 - 2.0 * v));
    let mut values = [[[0.0; 2]; 2]; 2];
    for (x, yz) in values.iter_mut().enumerate() {
        for (y, zs) in yz.iter_mut().enumerate() {
            for (z, value) in zs.iter_mut().enumerate() {
                *value = lattice_value(
                    cell[0] + x as i64,
                    cell[1] + y as i64,
                    cell[2] + z as i64,
                    seed,
                );
            }
        }
    }
    let mut yz = [[0.0; 2]; 2];
    for y in 0..2 {
        for z in 0..2 {
            yz[y][z] = lerp(values[0][y][z], values[1][y][z], s[0]);
        }
    }
    let mut zz = [0.0; 2];
    for z in 0..2 {
        zz[z] = lerp(yz[0][z], yz[1][z], s[1]);
    }
    Ok(lerp(zz[0], zz[1], s[2]))
}

// Signed lattice coordinates intentionally use their two's-complement bit patterns.
#[allow(clippy::cast_precision_loss)]
fn lattice_value(x: i64, y: i64, z: i64, seed: Seed) -> f64 {
    let mut h = seed.0
        ^ x.cast_unsigned().wrapping_mul(0x9e37_79b1_85eb_ca87)
        ^ y.cast_unsigned().wrapping_mul(0xc2b2_ae3d_27d4_eb4f)
        ^ z.cast_unsigned().wrapping_mul(0x1656_67b1_9e37_79f9);
    h ^= h >> 30;
    h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h ^= h >> 27;
    h = h.wrapping_mul(0x94d0_49bb_1331_11eb);
    h ^= h >> 31;
    ((h >> 11) as f64) * (2.0 / ((1_u64 << 53) as f64)) - 1.0
}

fn mesh_with_normals(
    positions: Vec<[f64; 3]>,
    triangles: Vec<[u32; 3]>,
    mut normals: Vec<[f64; 3]>,
    uvs: Vec<[f64; 2]>,
    cancellation: Option<&CancellationToken>,
) -> Result<Mesh> {
    if normals.is_empty() {
        normals = vertex_normals(&positions, &triangles, cancellation)?;
    }
    Ok(Mesh {
        positions,
        triangles,
        normals,
        uvs,
    })
}

fn vertex_normals(
    positions: &[[f64; 3]],
    triangles: &[[u32; 3]],
    cancellation: Option<&CancellationToken>,
) -> Result<Vec<[f64; 3]>> {
    let mut normals = vec![[0.0; 3]; positions.len()];
    let mut normal_scales = vec![f64::NEG_INFINITY; positions.len()];
    for (index, tri) in triangles.iter().enumerate() {
        if index % 4096 == 0
            && let Some(token) = cancellation
        {
            token.check()?;
        }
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
    }
    let mut normalized = Vec::with_capacity(normals.len());
    for (index, normal) in normals.into_iter().enumerate() {
        if index % 4096 == 0
            && let Some(token) = cancellation
        {
            token.check()?;
        }
        normalized.push(normalize(normal)?);
    }
    Ok(normalized)
}

fn enforce_mesh_limits(mesh: &Mesh, limits: &GenerationLimits) -> Result<()> {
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
fn u32_index(value: usize) -> Result<u32> {
    u32::try_from(value).map_err(|_| Error::InvalidRecipe("mesh exceeds u32 index range".into()))
}
fn normalize(v: [f64; 3]) -> Result<[f64; 3]> {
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
                return Ok((normalize(raw_cross)?, area_scale.ln()));
            }
        }
    }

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
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn limits() -> GenerationLimits {
        GenerationLimits::default()
    }

    fn graph_with(operation: Operation, id: &str) -> Graph {
        let mut graph = Graph {
            schema_version: 1,
            nodes: BTreeMap::new(),
            output: id.into(),
        };
        graph.nodes.insert(id.into(), operation);
        graph
    }

    fn face_normal(mesh: &Mesh, tri: [u32; 3]) -> [f64; 3] {
        let a = mesh.positions[tri[0] as usize];
        let b = mesh.positions[tri[1] as usize];
        let c = mesh.positions[tri[2] as usize];
        cross(sub(b, a), sub(c, a))
    }

    #[test]
    fn cube_has_closed_outward_winding_and_expected_counts() {
        let mesh = evaluate_graph(&Graph::cube([2.0; 3]), Seed(0), &limits())
            .expect("test operation succeeds");
        assert_eq!((mesh.positions.len(), mesh.triangles.len()), (8, 12));
        for triangle in &mesh.triangles {
            let center = mesh.positions[triangle[0] as usize];
            let normal = face_normal(&mesh, *triangle);
            assert!(normal[0] * center[0] + normal[1] * center[1] + normal[2] * center[2] > 0.0);
        }
        let mut edges = BTreeMap::<(u32, u32), usize>::new();
        for [a, b, c] in &mesh.triangles {
            for (u, v) in [(*a, *b), (*b, *c), (*c, *a)] {
                *edges.entry((u.min(v), u.max(v))).or_default() += 1;
            }
        }
        assert!(edges.values().all(|count| *count == 2));
    }

    #[test]
    fn tiny_cube_keeps_finite_unit_normals_and_outward_winding() {
        for size in [1.0e-300, 1.0e-10, 1.0e200, 1.0e300] {
            let mesh = evaluate_graph(&Graph::cube([size; 3]), Seed(0), &limits())
                .expect("test operation succeeds");
            assert_eq!((mesh.positions.len(), mesh.triangles.len()), (8, 12));
            for normal in &mesh.normals {
                assert!(normal.iter().all(|component| component.is_finite()));
                assert!((norm(*normal) - 1.0).abs() < 1.0e-12);
            }
            for triangle in &mesh.triangles {
                let vertex = triangle[0] as usize;
                let position = mesh.positions[vertex];
                let normal = mesh.normals[vertex];
                for axis in 0..3 {
                    assert_ne!(normal[axis], 0.0);
                    assert_eq!(
                        normal[axis].is_sign_negative(),
                        position[axis].is_sign_negative()
                    );
                }
            }
        }
    }

    #[test]
    fn inverse_transpose_normals_survive_extreme_nonzero_scales() {
        let mut recipe = AssetRecipe::cube("anisotropic", [1.0; 3]);
        recipe.objects[0].transform.scale = [1.0e-310, 1.0e308, 1.0e308];
        let scene = evaluate(&recipe, Seed(0), &limits()).expect("test operation succeeds");
        for normal in &scene.objects[0].mesh.normals {
            assert!(normal.iter().all(|component| component.is_finite()));
            assert!((norm(*normal) - 1.0).abs() < 1.0e-12);
        }

        let mut recipe = AssetRecipe::cube("axis-normal", [1.0; 3]);
        recipe.objects[0].geometry = GeometrySource::Mesh {
            mesh: Mesh {
                positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
                triangles: vec![[0, 1, 2]],
                normals: vec![[0.0, 1.0, 0.0]; 3],
                uvs: vec![],
            },
        };
        recipe.objects[0].transform.scale = [1.0e-310, 1.0e308, 1.0e308];
        let scene = evaluate(&recipe, Seed(0), &limits()).expect("test operation succeeds");
        for normal in &scene.objects[0].mesh.normals {
            assert!(normal.iter().all(|component| component.is_finite()));
            assert!((norm(*normal) - 1.0).abs() < 1.0e-12);
            assert!(normal[1] > 1.0 - 1.0e-12);
        }
    }

    #[test]
    fn triangle_normals_survive_large_offsets_and_tiny_edges() {
        let mut recipe = AssetRecipe::cube("offset-thin", [1.0; 3]);
        recipe.objects[0].geometry = GeometrySource::Mesh {
            mesh: Mesh {
                positions: vec![
                    [1.0e308, 0.0, 0.0],
                    [1.0e308, 1.0e-308, 0.0],
                    [1.0e308, 0.0, 1.0e-308],
                ],
                triangles: vec![[0, 1, 2]],
                normals: vec![],
                uvs: vec![],
            },
        };
        let scene = evaluate(&recipe, Seed(0), &limits()).expect("test operation succeeds");
        for normal in &scene.objects[0].mesh.normals {
            assert!(normal.iter().all(|component| component.is_finite()));
            assert!((norm(*normal) - 1.0).abs() < 1.0e-12);
            assert!(normal[0] > 1.0 - 1.0e-12);
        }
    }

    #[test]
    fn triangle_normal_retains_representable_cross_after_direction_rounding() {
        let mut recipe = AssetRecipe::cube("long-thin", [1.0; 3]);
        recipe.objects[0].geometry = GeometrySource::Mesh {
            mesh: Mesh {
                positions: vec![[0.0; 3], [1.0e308, 0.0, 0.0], [1.0e308, 1.0e-308, 0.0]],
                triangles: vec![[0, 1, 2]],
                normals: vec![],
                uvs: vec![],
            },
        };
        let scene = evaluate(&recipe, Seed(0), &limits()).expect("test operation succeeds");
        for normal in &scene.objects[0].mesh.normals {
            assert!(normal.iter().all(|component| component.is_finite()));
            assert!((norm(*normal) - 1.0).abs() < 1.0e-12);
            assert!(normal[2] > 1.0 - 1.0e-12);
        }
    }

    #[test]
    fn exactly_collinear_triangle_is_still_rejected() {
        let mut recipe = AssetRecipe::cube("collinear", [1.0; 3]);
        recipe.objects[0].geometry = GeometrySource::Mesh {
            mesh: Mesh {
                positions: vec![
                    [0.0; 3],
                    [1.0e100, 3.0e100, 7.0e100],
                    [2.0e100, 6.0e100, 14.0e100],
                ],
                triangles: vec![[0, 1, 2]],
                normals: vec![],
                uvs: vec![],
            },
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
            mesh: Mesh {
                positions: vec![
                    [0.0, 0.0, 0.0],
                    [10.0, 0.0, 0.0],
                    [0.0, 10.0, 0.0],
                    [0.0, 1.0, 0.0],
                    [0.0, 0.0, 1.0],
                ],
                triangles: vec![[0, 1, 2], [0, 3, 4]],
                normals: vec![],
                uvs: vec![],
            },
        };
        let scene = evaluate(&recipe, Seed(0), &limits()).expect("test operation succeeds");
        let shared = scene.objects[0].mesh.normals[0];
        assert!(shared[2] > 0.99);
        assert!(shared[0] < 0.02);
    }

    #[test]
    fn grid_subdivisions_are_cells_and_sphere_has_non_degenerate_poles() {
        let grid_mesh = evaluate_graph(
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
        .expect("test operation succeeds");
        assert_eq!(
            (grid_mesh.positions.len(), grid_mesh.triangles.len()),
            (12, 12)
        );
        let sphere_mesh = evaluate_graph(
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
        .expect("test operation succeeds");
        assert_eq!(
            (sphere_mesh.positions.len(), sphere_mesh.triangles.len()),
            (26, 48)
        );
        for triangle in &sphere_mesh.triangles {
            let n = face_normal(&sphere_mesh, *triangle);
            assert!(norm(n) > 1.0e-12);
            let p = sphere_mesh.positions[triangle[0] as usize];
            assert!(n[0] * p[0] + n[1] * p[1] + n[2] * p[2] > 0.0);
        }
    }

    #[test]
    fn join_offsets_indexes_without_merging_meshes() {
        let graph = Graph {
            schema_version: 1,
            nodes: BTreeMap::from([
                ("left".into(), Operation::Cube { size: [1.0; 3] }),
                ("right".into(), Operation::Cube { size: [1.0; 3] }),
                (
                    "joined".into(),
                    Operation::Join {
                        inputs: vec!["left".into(), "right".into()],
                    },
                ),
            ]),
            output: "joined".into(),
        };
        let mesh = evaluate_graph(&graph, Seed(0), &limits()).expect("test operation succeeds");
        assert_eq!((mesh.positions.len(), mesh.triangles.len()), (16, 24));
        assert!(
            mesh.triangles[12..]
                .iter()
                .flatten()
                .all(|index| *index >= 8)
        );

        let repeated = Graph {
            schema_version: 1,
            nodes: BTreeMap::from([
                ("cube".into(), Operation::Cube { size: [1.0; 3] }),
                (
                    "joined".into(),
                    Operation::Join {
                        inputs: vec!["cube".into(), "cube".into()],
                    },
                ),
            ]),
            output: "joined".into(),
        };
        let repeated_mesh =
            evaluate_graph(&repeated, Seed(0), &limits()).expect("test operation succeeds");
        assert_eq!(
            (repeated_mesh.positions.len(), repeated_mesh.triangles.len()),
            (16, 24)
        );
    }

    #[test]
    fn shared_graph_input_is_preserved_for_each_consumer() {
        let graph = Graph {
            schema_version: 1,
            nodes: BTreeMap::from([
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
            output: "joined".into(),
        };

        let mesh = evaluate_graph(&graph, Seed(0), &limits()).expect("test operation succeeds");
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
        let scene = evaluate(&recipe, Seed(0), &limits()).expect("test operation succeeds");
        let mesh = &scene.objects[0].mesh;
        assert_eq!(mesh.positions[0], [3.0, 1.0, 2.0]);
        for triangle in &mesh.triangles {
            let n = face_normal(mesh, *triangle);
            let p = mesh.positions[triangle[0] as usize];
            assert!(n[0] * (p[0] - 1.0) + n[1] * (p[1] - 2.0) + n[2] * (p[2] - 3.0) > 0.0);
        }
        let bounds = scene
            .metrics()
            .expect("test operation succeeds")
            .bounds
            .expect("test operation succeeds");
        assert_eq!(bounds.min, [-1.0, 1.0, 2.0]);
        assert_eq!(bounds.max, [3.0, 3.0, 4.0]);
    }

    #[test]
    fn tiny_negative_scale_still_flips_winding() {
        let mut recipe = AssetRecipe::cube("tiny", [1.0; 3]);
        recipe.objects[0].transform.scale = [-1.0e-110, 1.0e-110, 1.0e-110];
        let scene = evaluate(&recipe, Seed(0), &limits()).expect("test operation succeeds");
        let mesh = &scene.objects[0].mesh;
        for triangle in &mesh.triangles {
            let normal = face_normal(mesh, *triangle);
            let point = mesh.positions[triangle[0] as usize];
            let axis = (0..3)
                .max_by(|left, right| normal[*left].abs().total_cmp(&normal[*right].abs()))
                .expect("test operation succeeds");
            assert_ne!(normal[axis], 0.0);
            assert_eq!(
                normal[axis].is_sign_negative(),
                point[axis].is_sign_negative()
            );
        }
    }

    #[test]
    fn noise_is_repeatable_and_seed_sensitive() {
        let graph = Graph {
            schema_version: 1,
            nodes: BTreeMap::from([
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
            output: "noise".into(),
        };
        let a = evaluate_graph(&graph, Seed(8), &limits()).expect("test operation succeeds");
        let b = evaluate_graph(&graph, Seed(8), &limits()).expect("test operation succeeds");
        let c = evaluate_graph(&graph, Seed(9), &limits()).expect("test operation succeeds");
        assert_eq!(a, b);
        assert_ne!(a.positions, c.positions);

        let huge_domain = Graph {
            schema_version: 1,
            nodes: BTreeMap::from([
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
            output: "noise".into(),
        };
        assert!(matches!(
            evaluate_graph(&huge_domain, Seed(0), &limits()),
            Err(Error::InvalidRecipe(_))
        ));
    }

    #[test]
    fn rejects_bad_indexes_and_limits_before_mesh_copy() {
        let bad = Mesh {
            positions: vec![[0.0; 3]; 3],
            triangles: vec![[0, 1, 3]],
            normals: vec![],
            uvs: vec![],
        };
        let mut recipe = AssetRecipe::cube("bad", [1.0; 3]);
        recipe.objects[0].geometry = GeometrySource::Mesh { mesh: bad };
        assert!(evaluate(&recipe, Seed(0), &limits()).is_err());
        let mut small = limits();
        small.max_vertices = 7;
        assert!(evaluate_graph(&Graph::cube([1.0; 3]), Seed(0), &small).is_err());

        let degenerate = Mesh {
            positions: vec![[0.0; 3], [1.0; 3], [2.0; 3]],
            triangles: vec![[0, 1, 2]],
            normals: vec![],
            uvs: vec![],
        };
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
        let mesh = evaluate_graph(&graph, Seed(0), &limits()).expect("test operation succeeds");
        assert_eq!((mesh.positions.len(), mesh.triangles.len()), (8, 12));
    }

    #[test]
    fn generation_checks_pre_cancelled_request_and_rejects_imports() {
        let generator = NativeGenerator::new();
        let recipe = AssetRecipe::cube("cube", [1.0; 3]);
        let cancelled = CancellationToken::new();
        cancelled.cancel();
        let formats = [];
        let request = GenerationRequest {
            recipe: &recipe,
            output_dir: Path::new("."),
            formats: &formats,
            seed: Seed(0),
            limits: &limits(),
            cancellation: &cancelled,
        };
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
            mesh: Mesh {
                positions: vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 3.0, 1.0]],
                triangles: vec![[0, 1, 2]],
                normals: vec![],
                uvs: vec![],
            },
        };
        let terrain_graph = Graph {
            schema_version: 1,
            nodes: BTreeMap::from([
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
            output: "detail".into(),
        };
        let mut terrain = AssetRecipe::cube("terrain", [1.0; 3]);
        terrain.objects[0].geometry = GeometrySource::Graph {
            graph: terrain_graph,
        };
        let seed = Seed(47);

        for recipe in [asymmetric, mesh_recipe, terrain] {
            let report = analyze(&recipe, seed, &limits()).expect("test operation succeeds");
            assert_eq!(report.schema_version, 1);
            assert_eq!(
                report.recipe_hash,
                recipe.canonical_hash().expect("test operation succeeds")
            );
            assert_eq!(report.generator, NativeGenerator.descriptor());
            assert_eq!(report.seed, seed);
            assert_eq!(
                report.metrics,
                evaluate(&recipe, seed, &limits())
                    .expect("test operation succeeds")
                    .metrics()
                    .expect("test operation succeeds")
            );
        }
    }

    #[test]
    fn analysis_report_is_deterministic_for_replayed_seed() {
        let mut recipe = AssetRecipe::cube("seeded", [2.0; 3]);
        recipe.objects[0].geometry = GeometrySource::Graph {
            graph: Graph {
                schema_version: 1,
                nodes: BTreeMap::from([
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
                output: "noise".into(),
            },
        };
        let first = analyze(&recipe, Seed(17), &limits()).expect("test operation succeeds");
        let replay = analyze(&recipe, Seed(17), &limits()).expect("test operation succeeds");
        let other_seed = analyze(&recipe, Seed(18), &limits()).expect("test operation succeeds");
        assert_eq!(first, replay);
        assert_ne!(first.seed, other_seed.seed);
        assert_ne!(first.metrics, other_seed.metrics);
        let serialized = serde_json::to_vec(&first).expect("test operation succeeds");
        assert_eq!(
            serde_json::from_slice::<NativeAnalysis>(&serialized).expect("test operation succeeds"),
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
            .expect("test operation succeeds");
        let generator = NativeGenerator::new();
        let formats = [];
        let output = tempfile::tempdir().expect("test operation succeeds");
        let generated = generator
            .generate(&GenerationRequest {
                recipe: &recipe,
                output_dir: output.path(),
                formats: &formats,
                seed: Seed(3),
                limits: &limits(),
                cancellation: &CancellationToken::new(),
            })
            .expect("test operation succeeds");
        assert_eq!(report.metrics, generated.metrics);
        assert_eq!(
            fs::read_dir(output.path())
                .expect("test operation succeeds")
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
        let directory = tempfile::tempdir().expect("test operation succeeds");
        let formats = [OutputFormat::Obj];
        let request = GenerationRequest {
            recipe: &recipe,
            output_dir: directory.path(),
            formats: &formats,
            seed: Seed(0),
            limits: &small_limits,
            cancellation: &cancellation,
        };
        assert!(matches!(
            generator.generate(&request),
            Err(Error::InvalidRecipe(_))
        ));
    }
}
