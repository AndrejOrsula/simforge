//! Portable graph evaluation and deterministic primitive construction.

use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{PI, TAU};

use simforge_core::{
    AssetRecipe, CancellationToken, Error, GenerationLimits, GeometrySource, Mesh, Result, Seed,
    Transform,
};
use simforge_graph::{Graph, Operation};

/// Evaluate a validated graph using deterministic streams derived from `seed`.
///
/// # Errors
///
/// Returns an error when graph validation, geometry evaluation, or generation-limit checks fail.
pub fn evaluate_graph(graph: &Graph, seed: Seed, limits: &GenerationLimits) -> Result<Mesh> {
    evaluate_graph_cancellable(graph, seed, limits, &CancellationToken::new())
}

/// Evaluate a graph, checking cancellation during graph geometry work.
///
/// Graph and structural mesh validation are bounded by `limits` but are not interruptible.
/// Cancellation is checked before validation, during geometry work, and after successful
/// evaluation before this function returns. A request racing with the final check may still
/// arrive after the function returns.
///
/// # Errors
///
/// Returns [`Error::Cancelled`] when cancellation is requested, or an error when
/// graph validation, geometry evaluation, or generation-limit checks fail.
pub fn evaluate_graph_cancellable(
    graph: &Graph,
    seed: Seed,
    limits: &GenerationLimits,
    cancellation: &CancellationToken,
) -> Result<Mesh> {
    cancellation.check()?;
    let mesh = evaluate_graph_inner(graph, seed, limits, Some(cancellation))?;
    cancellation.check()?;
    Ok(mesh)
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
    evaluate_recipe_graph_cancellable(
        recipe,
        object_index,
        seed,
        limits,
        &CancellationToken::new(),
    )
}

/// Evaluate a recipe object's graph, checking cancellation during bounded geometry work.
///
/// Cancellation is checked before recipe validation, during geometry work, and after
/// successful evaluation before this function returns. Recipe, graph, and structural
/// mesh validation are bounded by `limits` but are not interruptible. A request racing
/// with the final check may still arrive after the function returns.
///
/// # Errors
///
/// Returns [`Error::Cancelled`] when cancellation is requested, or an error when recipe
/// or graph validation fails, the object index is invalid, or the object has no graph.
pub fn evaluate_recipe_graph_cancellable(
    recipe: &AssetRecipe,
    object_index: usize,
    seed: Seed,
    limits: &GenerationLimits,
    cancellation: &CancellationToken,
) -> Result<Mesh> {
    cancellation.check()?;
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
    let mesh = evaluate_graph_inner(
        graph,
        seed.derive("object", object_index as u64),
        limits,
        Some(cancellation),
    )?;
    cancellation.check()?;
    Ok(mesh)
}

fn for_each_input<'a>(
    operation: &'a Operation,
    mut visit: impl FnMut(&'a str) -> Result<()>,
) -> Result<()> {
    match operation {
        Operation::Transform { input, .. } | Operation::NoiseDisplace { input, .. } => {
            visit(input)?;
        }
        Operation::Join { inputs } => {
            for input in inputs {
                visit(input)?;
            }
        }
        Operation::Cube { .. }
        | Operation::Grid { .. }
        | Operation::UvSphere { .. }
        | Operation::Cylinder { .. }
        | Operation::Cone { .. } => {}
        _ => return Err(unsupported_operation(operation)),
    }
    Ok(())
}

fn unsupported_operation(operation: &Operation) -> Error {
    Error::Unsupported(format!(
        "native graph operation {operation:?} is unsupported"
    ))
}

#[allow(clippy::too_many_lines)] // Keep topological evaluation and mesh lifetime accounting together.
pub(super) fn evaluate_graph_inner(
    graph: &Graph,
    seed: Seed,
    limits: &GenerationLimits,
    cancellation: Option<&CancellationToken>,
) -> Result<Mesh> {
    if let Some(token) = cancellation {
        token.check()?;
    }
    let graph_limits = simforge_graph::GraphLimits {
        max_nodes: limits.graph.max_nodes,
        max_edges: limits.graph.max_edges,
        max_depth: limits.graph.max_depth,
        max_vertices: limits.graph.max_vertices.min(limits.max_vertices),
        max_triangles: limits.graph.max_triangles.min(limits.max_triangles),
    };
    let analysis = graph.validate(&graph_limits)?;
    let reachable = reachable_graph_nodes(graph, cancellation)?;
    let remaining_users = graph_input_users(graph, &reachable, cancellation)?;
    evaluate_graph_order(
        graph,
        &analysis.order,
        &reachable,
        remaining_users,
        seed,
        limits,
        cancellation,
    )
}

fn reachable_graph_nodes<'a>(
    graph: &'a Graph,
    cancellation: Option<&CancellationToken>,
) -> Result<BTreeSet<&'a str>> {
    let mut reachable = BTreeSet::<&str>::new();
    let mut pending = vec![graph.output.as_str()];
    let mut visited = 0_usize;
    while let Some(id) = pending.pop() {
        super::native_generator::check_every(visited, 256, cancellation)?;
        visited += 1;
        if !reachable.insert(id) {
            continue;
        }
        let operation = graph
            .nodes
            .get(id)
            .ok_or_else(|| Error::InvalidRecipe(format!("missing graph node {id:?}")))?;
        match operation {
            Operation::Transform { input, .. } | Operation::NoiseDisplace { input, .. } => {
                pending.push(input);
            }
            Operation::Join { inputs } => pending.extend(inputs.iter().map(String::as_str)),
            Operation::Cube { .. }
            | Operation::Grid { .. }
            | Operation::UvSphere { .. }
            | Operation::Cylinder { .. }
            | Operation::Cone { .. } => {}
            _ => return Err(unsupported_operation(operation)),
        }
    }
    Ok(reachable)
}

fn graph_input_users<'a>(
    graph: &'a Graph,
    reachable: &BTreeSet<&'a str>,
    cancellation: Option<&CancellationToken>,
) -> Result<BTreeMap<&'a str, usize>> {
    let mut remaining_users = BTreeMap::<&str, usize>::new();
    for (index, id) in reachable.iter().enumerate() {
        super::native_generator::check_every(index, 256, cancellation)?;
        let operation = graph
            .nodes
            .get(*id)
            .ok_or_else(|| Error::InvalidRecipe(format!("missing graph node {id:?}")))?;
        for_each_input(operation, |input| {
            let count = remaining_users.entry(input).or_default();
            *count = count
                .checked_add(1)
                .ok_or_else(|| Error::InvalidRecipe("graph input count overflow".into()))?;
            Ok(())
        })?;
    }
    Ok(remaining_users)
}

fn evaluate_graph_order(
    graph: &Graph,
    order: &[String],
    reachable: &BTreeSet<&str>,
    mut remaining_users: BTreeMap<&str, usize>,
    seed: Seed,
    limits: &GenerationLimits,
    cancellation: Option<&CancellationToken>,
) -> Result<Mesh> {
    let context = EvaluationContext {
        graph,
        seed,
        limits,
        cancellation,
    };
    let mut outputs = BTreeMap::<&str, Mesh>::new();
    for id in order {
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
        let mesh =
            evaluate_graph_operation(&context, id, operation, &mut outputs, &remaining_users)?;
        super::native_generator::enforce_mesh_limits(&mesh, context.limits)?;
        outputs.insert(id.as_str(), mesh);
        release_graph_inputs(operation, context.graph, &mut outputs, &mut remaining_users)?;
    }
    outputs
        .remove(context.graph.output.as_str())
        .ok_or_else(|| {
            Error::InvalidRecipe(format!(
                "missing evaluated graph output {:?}",
                context.graph.output
            ))
        })
}

struct EvaluationContext<'a> {
    graph: &'a Graph,
    seed: Seed,
    limits: &'a GenerationLimits,
    cancellation: Option<&'a CancellationToken>,
}

fn evaluate_graph_operation<'a>(
    context: &EvaluationContext<'_>,
    id: &'a str,
    operation: &Operation,
    outputs: &mut BTreeMap<&'a str, Mesh>,
    remaining_users: &BTreeMap<&'a str, usize>,
) -> Result<Mesh> {
    if let Some(mesh) = evaluate_primitive(operation, context.cancellation)? {
        return Ok(mesh);
    }
    evaluate_modifier(context, id, operation, outputs, remaining_users)
}

fn evaluate_primitive(
    operation: &Operation,
    cancellation: Option<&CancellationToken>,
) -> Result<Option<Mesh>> {
    if let Some(mesh) = evaluate_box_primitive(operation, cancellation)? {
        return Ok(Some(mesh));
    }
    evaluate_round_primitive(operation, cancellation)
}

fn evaluate_box_primitive(
    operation: &Operation,
    cancellation: Option<&CancellationToken>,
) -> Result<Option<Mesh>> {
    let mesh = match operation {
        Operation::Cube { size } => cube(*size, cancellation)?,
        Operation::Grid { size, subdivisions } => grid(*size, *subdivisions, cancellation)?,
        _ => return Ok(None),
    };
    Ok(Some(mesh))
}

fn evaluate_round_primitive(
    operation: &Operation,
    cancellation: Option<&CancellationToken>,
) -> Result<Option<Mesh>> {
    let mesh = match operation {
        Operation::UvSphere {
            radius,
            segments,
            rings,
        } => sphere(*radius, *segments, *rings, cancellation)?,
        Operation::Cylinder {
            radius,
            depth,
            segments,
        } => cylinder(*radius, *depth, *segments, cancellation)?,
        Operation::Cone {
            radius,
            depth,
            segments,
        } => cone(*radius, *depth, *segments, cancellation)?,
        _ => return Ok(None),
    };
    Ok(Some(mesh))
}

fn evaluate_modifier<'a>(
    context: &EvaluationContext<'_>,
    id: &'a str,
    operation: &Operation,
    outputs: &mut BTreeMap<&'a str, Mesh>,
    remaining_users: &BTreeMap<&'a str, usize>,
) -> Result<Mesh> {
    let mut state = GraphNodeState {
        id,
        outputs,
        remaining_users,
    };
    match operation {
        Operation::Transform {
            input,
            translation,
            rotation_xyz,
            scale,
        } => evaluate_graph_transform(
            context,
            input,
            *translation,
            *rotation_xyz,
            *scale,
            &mut state,
        ),
        Operation::Join { inputs } => join(
            inputs,
            state.outputs,
            state.id,
            &context.graph.output,
            state.remaining_users,
            context.limits,
            context.cancellation,
        ),
        Operation::NoiseDisplace {
            input,
            amplitude,
            frequency,
            seed: operation_seed,
        } => evaluate_graph_noise(
            context,
            input,
            *amplitude,
            *frequency,
            *operation_seed,
            &mut state,
        ),
        _ => Err(unsupported_operation(operation)),
    }
}

struct GraphNodeState<'a, 'b> {
    id: &'a str,
    outputs: &'b mut BTreeMap<&'a str, Mesh>,
    remaining_users: &'b BTreeMap<&'a str, usize>,
}

fn evaluate_graph_transform(
    context: &EvaluationContext<'_>,
    input: &str,
    translation: [f64; 3],
    rotation_xyz: [f64; 3],
    scale: [f64; 3],
    state: &mut GraphNodeState<'_, '_>,
) -> Result<Mesh> {
    let source = take_input_mesh(
        input,
        state.id,
        state.outputs,
        &context.graph.output,
        state.remaining_users.get(input) == Some(&1),
    )?;
    super::native_generator::transform_mesh(
        source,
        &Transform {
            translation,
            rotation_xyz,
            scale,
        },
        context.cancellation,
    )
}

fn evaluate_graph_noise(
    context: &EvaluationContext<'_>,
    input: &str,
    amplitude: f64,
    frequency: f64,
    operation_seed: u64,
    state: &mut GraphNodeState<'_, '_>,
) -> Result<Mesh> {
    let source = take_input_mesh(
        input,
        state.id,
        state.outputs,
        &context.graph.output,
        state.remaining_users.get(input) == Some(&1),
    )?;
    noise_displace(
        source,
        amplitude,
        frequency,
        context.seed.derive(state.id, operation_seed),
        context.cancellation,
    )
}

fn release_graph_inputs(
    operation: &Operation,
    graph: &Graph,
    outputs: &mut BTreeMap<&str, Mesh>,
    remaining_users: &mut BTreeMap<&str, usize>,
) -> Result<()> {
    for_each_input(operation, |input| {
        let remaining = remaining_users.get_mut(input).ok_or_else(|| {
            Error::InvalidRecipe(format!("missing graph input accounting for {input:?}"))
        })?;
        *remaining = remaining.checked_sub(1).ok_or_else(|| {
            Error::InvalidRecipe(format!("graph input accounting underflow for {input:?}"))
        })?;
        if *remaining == 0 && input != graph.output {
            outputs.remove(input);
        }
        Ok(())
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
    super::native_generator::mesh_with_normals(positions, triangles, vec![], vec![], cancellation)
}

/// Append `count` rim vertices at height `z`, starting on +X and running
/// counterclockwise about +Z.
// Segment counts are bounded by the validated graph limits before allocation.
#[allow(clippy::cast_precision_loss)]
fn push_rim(
    positions: &mut Vec<[f64; 3]>,
    radius: f64,
    z: f64,
    count: usize,
    cancellation: Option<&CancellationToken>,
) -> Result<()> {
    for segment in 0..count {
        super::native_generator::check_every(segment, 256, cancellation)?;
        let angle = TAU * segment as f64 / count as f64;
        let (sin, cos) = angle.sin_cos();
        positions.push([radius * cos, radius * sin, z]);
    }
    Ok(())
}

/// Call `emit(segment, next)` with the vertex indices of each rim edge, the
/// last segment wrapping to the first.
fn for_each_rim_edge(
    count: usize,
    cancellation: Option<&CancellationToken>,
    mut emit: impl FnMut(u32, u32),
) -> Result<()> {
    for segment in 0..count {
        super::native_generator::check_every(segment, 256, cancellation)?;
        let next = (segment + 1) % count;
        emit(
            super::native_generator::u32_index(segment)?,
            super::native_generator::u32_index(next)?,
        );
    }
    Ok(())
}

/// Closed Z-centered cylinder. Vertex order: bottom rim, top rim, bottom cap
/// center, top cap center.
fn cylinder(
    radius: f64,
    depth: f64,
    segments: u32,
    cancellation: Option<&CancellationToken>,
) -> Result<Mesh> {
    let count = segments as usize;
    let vertex_count = count
        .checked_mul(2)
        .and_then(|value| value.checked_add(2))
        .ok_or_else(|| Error::InvalidRecipe("cylinder vertex count overflow".into()))?;
    super::native_generator::u32_index(vertex_count)?;
    let triangle_count = count
        .checked_mul(4)
        .ok_or_else(|| Error::InvalidRecipe("cylinder triangle count overflow".into()))?;
    let mut positions = Vec::with_capacity(vertex_count);
    let half_depth = depth * 0.5;
    push_rim(&mut positions, radius, -half_depth, count, cancellation)?;
    push_rim(&mut positions, radius, half_depth, count, cancellation)?;
    // The vertex count fits u32, so these index sums cannot overflow.
    let bottom_center = 2 * segments;
    let top_center = bottom_center + 1;
    positions.push([0.0, 0.0, -half_depth]);
    positions.push([0.0, 0.0, half_depth]);

    let mut triangles = Vec::with_capacity(triangle_count);
    for_each_rim_edge(count, cancellation, |bottom, bottom_next| {
        let (top, top_next) = (segments + bottom, segments + bottom_next);
        triangles.push([bottom_center, bottom_next, bottom]);
        triangles.push([top_center, top, top_next]);
        triangles.push([bottom, bottom_next, top_next]);
        triangles.push([bottom, top_next, top]);
    })?;
    super::native_generator::mesh_with_normals(positions, triangles, vec![], vec![], cancellation)
}

/// Closed Z-centered cone. Vertex order: base rim, apex, base center.
fn cone(
    radius: f64,
    depth: f64,
    segments: u32,
    cancellation: Option<&CancellationToken>,
) -> Result<Mesh> {
    let count = segments as usize;
    let vertex_count = count
        .checked_add(2)
        .ok_or_else(|| Error::InvalidRecipe("cone vertex count overflow".into()))?;
    super::native_generator::u32_index(vertex_count)?;
    let triangle_count = count
        .checked_mul(2)
        .ok_or_else(|| Error::InvalidRecipe("cone triangle count overflow".into()))?;
    let half_depth = depth * 0.5;
    let mut positions = Vec::with_capacity(vertex_count);
    push_rim(&mut positions, radius, -half_depth, count, cancellation)?;
    // The vertex count fits u32, so this index sum cannot overflow.
    let apex = segments;
    let bottom_center = apex + 1;
    positions.push([0.0, 0.0, half_depth]);
    positions.push([0.0, 0.0, -half_depth]);

    let mut triangles = Vec::with_capacity(triangle_count);
    for_each_rim_edge(count, cancellation, |current, next| {
        triangles.push([current, next, apex]);
        triangles.push([bottom_center, next, current]);
    })?;
    super::native_generator::mesh_with_normals(positions, triangles, vec![], vec![], cancellation)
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
    super::native_generator::u32_index(count)?;
    let tri_count = cx
        .checked_mul(cy)
        .and_then(|v| v.checked_mul(2))
        .ok_or_else(|| Error::InvalidRecipe("grid triangle count overflow".into()))?;
    let positions = grid_positions(size, [cx, cy], [nx, ny], count, cancellation)?;
    let triangles = grid_triangles([cx, cy], nx, tri_count, cancellation)?;
    let uvs = grid_uvs(&positions, size);
    super::native_generator::mesh_with_normals(positions, triangles, vec![], uvs, cancellation)
}

#[allow(clippy::cast_precision_loss)] // Validated cell counts fit exact f64 integer range.
fn grid_positions(
    size: [f64; 2],
    cells: [usize; 2],
    dimensions: [usize; 2],
    count: usize,
    cancellation: Option<&CancellationToken>,
) -> Result<Vec<[f64; 3]>> {
    let [cx, cy] = cells;
    let [nx, ny] = dimensions;
    let mut positions = Vec::with_capacity(count);
    for iy in 0..ny {
        let y = (iy as f64 / cy as f64 - 0.5) * size[1];
        for ix in 0..nx {
            super::native_generator::check_every(ix, 4096, cancellation)?;
            let x = (ix as f64 / cx as f64 - 0.5) * size[0];
            positions.push([x, y, 0.0]);
        }
    }
    Ok(positions)
}

fn grid_triangles(
    cells: [usize; 2],
    row_width: usize,
    triangle_count: usize,
    cancellation: Option<&CancellationToken>,
) -> Result<Vec<[u32; 3]>> {
    let [cx, cy] = cells;
    let mut triangles = Vec::with_capacity(triangle_count);
    for iy in 0..cy {
        for ix in 0..cx {
            super::native_generator::check_every(ix, 4096, cancellation)?;
            let a = super::native_generator::u32_index(iy * row_width + ix)?;
            let b = a + 1;
            let d = super::native_generator::u32_index((iy + 1) * row_width + ix)?;
            let c = d + 1;
            triangles.push([a, b, c]);
            triangles.push([a, c, d]);
        }
    }
    Ok(triangles)
}

fn grid_uvs(positions: &[[f64; 3]], size: [f64; 2]) -> Vec<[f64; 2]> {
    positions
        .iter()
        .map(|p| [p[0] / size[0] + 0.5, p[1] / size[1] + 0.5])
        .collect()
}

// u32 geometry limits keep the integer-to-f64 conversions within exact integer range.
#[allow(clippy::cast_precision_loss)]
fn sphere(
    radius: f64,
    segments: u32,
    rings: u32,
    cancellation: Option<&CancellationToken>,
) -> Result<Mesh> {
    let columns = segments as usize;
    let intervals = rings as usize;
    let body_rows = intervals - 1;
    let body_count = columns
        .checked_mul(body_rows)
        .ok_or_else(|| Error::InvalidRecipe("sphere vertex count overflow".into()))?;
    let count = body_count
        .checked_add(2)
        .ok_or_else(|| Error::InvalidRecipe("sphere vertex count overflow".into()))?;
    super::native_generator::u32_index(count)?;
    let (positions, bottom) = sphere_positions(radius, columns, intervals, count, cancellation)?;
    let triangle_count = columns
        .checked_mul(body_rows)
        .and_then(|n| n.checked_mul(2))
        .ok_or_else(|| Error::InvalidRecipe("sphere triangle count overflow".into()))?;
    let triangles = sphere_triangles(columns, body_rows, bottom, triangle_count, cancellation)?;
    let normals = sphere_normals(&positions, cancellation)?;
    let mut mesh = Mesh::new(positions, triangles);
    mesh.normals = normals;
    Ok(mesh)
}

fn sphere_normals(
    positions: &[[f64; 3]],
    cancellation: Option<&CancellationToken>,
) -> Result<Vec<[f64; 3]>> {
    let mut normals = Vec::with_capacity(positions.len());
    for (index, position) in positions.iter().enumerate() {
        super::native_generator::check_every(index, 4096, cancellation)?;
        normals.push(super::native_generator::normalize(*position)?);
    }
    Ok(normals)
}

#[allow(clippy::cast_precision_loss)] // Validated segment counts fit exact f64 integer range.
fn sphere_positions(
    radius: f64,
    columns: usize,
    intervals: usize,
    count: usize,
    cancellation: Option<&CancellationToken>,
) -> Result<(Vec<[f64; 3]>, u32)> {
    let mut positions = Vec::with_capacity(count);
    positions.push([0.0, 0.0, radius]);
    for row in 1..intervals {
        let theta = PI * row as f64 / intervals as f64;
        let (sin_t, cos_t) = theta.sin_cos();
        for column in 0..columns {
            super::native_generator::check_every(column, 4096, cancellation)?;
            let phi = TAU * column as f64 / columns as f64;
            let (sin_p, cos_p) = phi.sin_cos();
            positions.push([
                radius * sin_t * cos_p,
                radius * sin_t * sin_p,
                radius * cos_t,
            ]);
        }
    }
    let bottom = super::native_generator::u32_index(positions.len())?;
    positions.push([0.0, 0.0, -radius]);
    Ok((positions, bottom))
}

fn sphere_triangles(
    columns: usize,
    body_rows: usize,
    bottom: u32,
    triangle_count: usize,
    cancellation: Option<&CancellationToken>,
) -> Result<Vec<[u32; 3]>> {
    let mut triangles = Vec::with_capacity(triangle_count);
    append_sphere_top(&mut triangles, columns, cancellation)?;
    append_sphere_body(&mut triangles, columns, body_rows, cancellation)?;
    append_sphere_bottom(&mut triangles, columns, body_rows, bottom, cancellation)?;
    Ok(triangles)
}

fn append_sphere_top(
    triangles: &mut Vec<[u32; 3]>,
    columns: usize,
    cancellation: Option<&CancellationToken>,
) -> Result<()> {
    for column in 0..columns {
        super::native_generator::check_every(column, 4096, cancellation)?;
        let next = (column + 1) % columns;
        triangles.push([
            0,
            sphere_vertex(0, column, columns)?,
            sphere_vertex(0, next, columns)?,
        ]);
    }
    Ok(())
}

fn append_sphere_body(
    triangles: &mut Vec<[u32; 3]>,
    columns: usize,
    body_rows: usize,
    cancellation: Option<&CancellationToken>,
) -> Result<()> {
    for ring in 0..body_rows.saturating_sub(1) {
        for column in 0..columns {
            super::native_generator::check_every(column, 4096, cancellation)?;
            let next = (column + 1) % columns;
            let a = sphere_vertex(ring, column, columns)?;
            let b = sphere_vertex(ring, next, columns)?;
            let c = sphere_vertex(ring + 1, next, columns)?;
            let d = sphere_vertex(ring + 1, column, columns)?;
            triangles.push([a, d, c]);
            triangles.push([a, c, b]);
        }
    }
    Ok(())
}

fn append_sphere_bottom(
    triangles: &mut Vec<[u32; 3]>,
    columns: usize,
    body_rows: usize,
    bottom: u32,
    cancellation: Option<&CancellationToken>,
) -> Result<()> {
    for column in 0..columns {
        super::native_generator::check_every(column, 4096, cancellation)?;
        let next = (column + 1) % columns;
        triangles.push([
            sphere_vertex(body_rows - 1, column, columns)?,
            bottom,
            sphere_vertex(body_rows - 1, next, columns)?,
        ]);
    }
    Ok(())
}

fn sphere_vertex(ring: usize, column: usize, columns: usize) -> Result<u32> {
    super::native_generator::u32_index(1 + ring * columns + column % columns)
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
    let (vertices, triangles) = joined_counts(&meshes)?;
    if vertices > limits.max_vertices || triangles > limits.max_triangles {
        return Err(Error::InvalidRecipe(
            "join exceeds generation limits".into(),
        ));
    }
    super::native_generator::u32_index(vertices)?;
    let mut meshes = meshes.into_iter();
    let mut result = meshes
        .next()
        .ok_or_else(|| Error::InvalidRecipe("cannot join no meshes".into()))?;
    let mut all_normals = result.normals.len() == result.positions.len();
    let mut all_uvs = result.uvs.len() == result.positions.len();
    append_join_meshes(
        &mut result,
        meshes,
        &mut all_normals,
        &mut all_uvs,
        cancellation,
    )?;
    finish_join(
        result,
        all_normals,
        all_uvs,
        vertices,
        triangles,
        cancellation,
    )
}

fn append_join_meshes(
    result: &mut Mesh,
    meshes: impl Iterator<Item = Mesh>,
    all_normals: &mut bool,
    all_uvs: &mut bool,
    cancellation: Option<&CancellationToken>,
) -> Result<()> {
    for mesh in meshes {
        if let Some(token) = cancellation {
            token.check()?;
        }
        append_join_mesh(
            &mut *result,
            mesh,
            &mut *all_normals,
            &mut *all_uvs,
            cancellation,
        )?;
    }
    Ok(())
}

fn finish_join(
    mut result: Mesh,
    all_normals: bool,
    all_uvs: bool,
    vertices: usize,
    triangles: usize,
    cancellation: Option<&CancellationToken>,
) -> Result<Mesh> {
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
        result.normals = super::native_generator::vertex_normals(
            &result.positions,
            &result.triangles,
            cancellation,
        )?;
    }
    Ok(result)
}

fn joined_counts(meshes: &[Mesh]) -> Result<(usize, usize)> {
    meshes.iter().try_fold((0usize, 0usize), |acc, mesh| {
        Ok::<_, Error>((
            acc.0
                .checked_add(mesh.positions.len())
                .ok_or_else(|| Error::InvalidRecipe("join vertex count overflow".into()))?,
            acc.1
                .checked_add(mesh.triangles.len())
                .ok_or_else(|| Error::InvalidRecipe("join triangle count overflow".into()))?,
        ))
    })
}

fn append_join_mesh(
    result: &mut Mesh,
    mesh: Mesh,
    all_normals: &mut bool,
    all_uvs: &mut bool,
    cancellation: Option<&CancellationToken>,
) -> Result<()> {
    let offset = super::native_generator::u32_index(result.positions.len())?;
    let source_vertex_count = mesh.positions.len();
    result.positions.extend(mesh.positions);
    if mesh.normals.len() == source_vertex_count {
        result.normals.extend(mesh.normals);
    } else {
        *all_normals = false;
    }
    if mesh.uvs.len() == source_vertex_count {
        result.uvs.extend(mesh.uvs);
    } else {
        *all_uvs = false;
    }
    for (index, tri) in mesh.triangles.into_iter().enumerate() {
        super::native_generator::check_every(index, 4096, cancellation)?;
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
    Ok(())
}

fn noise_displace(
    mut mesh: Mesh,
    amplitude: f64,
    frequency: f64,
    seed: Seed,
    cancellation: Option<&CancellationToken>,
) -> Result<Mesh> {
    if mesh.normals.len() != mesh.positions.len() {
        mesh.normals = super::native_generator::vertex_normals(
            &mesh.positions,
            &mesh.triangles,
            cancellation,
        )?;
    }
    displace_positions(&mut mesh, amplitude, frequency, seed, cancellation)?;
    mesh.normals =
        super::native_generator::vertex_normals(&mesh.positions, &mesh.triangles, cancellation)?;
    Ok(mesh)
}

fn displace_positions(
    mesh: &mut Mesh,
    amplitude: f64,
    frequency: f64,
    seed: Seed,
    cancellation: Option<&CancellationToken>,
) -> Result<()> {
    for i in 0..mesh.positions.len() {
        super::native_generator::check_every(i, 4096, cancellation)?;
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
    Ok(())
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
            yz[y][z] = super::native_generator::lerp(values[0][y][z], values[1][y][z], s[0]);
        }
    }
    let mut zz = [0.0; 2];
    for z in 0..2 {
        zz[z] = super::native_generator::lerp(yz[0][z], yz[1][z], s[1]);
    }
    Ok(super::native_generator::lerp(zz[0], zz[1], s[2]))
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

#[cfg(test)]
mod tests {
    use simforge_core::{CancellationToken, Error};
    use simforge_graph::Operation;

    use super::{for_each_input, for_each_rim_edge, push_rim};

    fn cancelled() -> CancellationToken {
        let token = CancellationToken::new();
        token.cancel();
        token
    }

    #[test]
    fn rim_helpers_check_cancellation_before_the_first_segment() {
        let token = cancelled();
        let mut positions = Vec::new();
        assert!(matches!(
            push_rim(&mut positions, 1.0, 0.0, 1, Some(&token)),
            Err(Error::Cancelled)
        ));
        assert_eq!(positions, Vec::<[f64; 3]>::new());

        let mut edges = Vec::new();
        assert!(matches!(
            for_each_rim_edge(1, Some(&token), |segment, next| edges.push((segment, next))),
            Err(Error::Cancelled)
        ));
        assert_eq!(edges, Vec::<(u32, u32)>::new());
    }

    #[test]
    fn input_visitor_preserves_order_and_ignores_primitive_inputs() {
        let operations = [
            Operation::Transform {
                input: "transform_input".into(),
                translation: [0.0; 3],
                rotation_xyz: [0.0; 3],
                scale: [1.0; 3],
            },
            Operation::NoiseDisplace {
                input: "noise_input".into(),
                amplitude: 0.0,
                frequency: 1.0,
                seed: 0,
            },
            Operation::Join {
                inputs: vec!["first".into(), "second".into(), "first".into()],
            },
            Operation::Cube { size: [1.0; 3] },
            Operation::Grid {
                size: [1.0; 2],
                subdivisions: [1; 2],
            },
            Operation::UvSphere {
                radius: 1.0,
                segments: 3,
                rings: 2,
            },
            Operation::Cylinder {
                radius: 1.0,
                depth: 1.0,
                segments: 3,
            },
            Operation::Cone {
                radius: 1.0,
                depth: 1.0,
                segments: 3,
            },
        ];
        let mut visited = Vec::new();
        for operation in &operations {
            for_each_input(operation, |input| {
                visited.push(input);
                Ok(())
            })
            .expect("known graph operations should have supported input visitation");
        }
        assert_eq!(
            visited,
            ["transform_input", "noise_input", "first", "second", "first"]
        );
    }
}
