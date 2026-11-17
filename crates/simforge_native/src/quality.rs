//! Bounded, index-based topology and surface diagnostics for native meshes.

use std::array;
use std::cmp::{Ordering, Reverse};
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use simforge_core::{
    CancellationToken, Error, GenerationLimits, GeneratorDescriptor, GeometryStats, Mesh, Result,
    Seed,
};

const SCHEMA_VERSION: u32 = 1;
const CHECK_INTERVAL: usize = 1024;

/// Topology and geometric diagnostics for one indexed mesh.
///
/// Vertex indices define connectivity; coincident positions with different
/// indices remain separate. Repeated-index and zero-area triangles count as
/// degenerate and do not contribute to edge topology, connected components,
/// surface area, or signed volume. These counts describe the supplied mesh and
/// do not certify that it is suitable for a particular application.
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
#[serde(deny_unknown_fields)]
pub struct MeshQuality {
    /// Version of this report's serialized schema.
    pub schema_version: u32,
    /// Number of vertex positions in the mesh, including unused positions.
    pub vertices: usize,
    /// Number of triangles in the mesh, including degenerate triangles.
    pub triangles: usize,
    /// Number of distinct undirected index pairs used as edges by nondegenerate triangles.
    pub unique_edges: usize,
    /// Number of topology edges incident to exactly one nondegenerate triangle.
    pub boundary_edges: usize,
    /// Number of topology edges incident to more than two nondegenerate triangles.
    pub nonmanifold_edges: usize,
    /// Number of edges with exactly two incident triangles that traverse the edge in the same direction.
    pub inconsistent_winding_edges: usize,
    /// Number of edge-connected components among nondegenerate triangles.
    pub connected_components: usize,
    /// Number of vertex indices unused by every triangle, including degenerate triangles.
    pub isolated_vertices: usize,
    /// Number of repeated-index or geometrically zero-area triangles.
    pub degenerate_triangles: usize,
    /// Sum of nondegenerate triangle areas, or `None` if the finite result is not representable as `f64`.
    pub surface_area: Option<f64>,
    /// Algebraic signed volume, present only for a nonempty closed, consistently wound edge-manifold mesh
    /// without degenerate triangles and when the finite result is representable as `f64`.
    pub signed_volume: Option<f64>,
}

/// Quality report attached to a named scene object.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
#[serde(deny_unknown_fields)]
pub struct ObjectQuality {
    /// Name of the scene object in the analyzed recipe.
    pub name: String,
    /// Index-based topology and geometric diagnostics for this object's mesh.
    pub quality: MeshQuality,
}

/// Quality analysis identity and ordered per-object reports.
///
/// Recipe geometry is evaluated by the native backend before its object meshes
/// are diagnosed. This report is separate from [`super::NativeAnalysis`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
#[serde(deny_unknown_fields)]
pub struct NativeQualityAnalysis {
    /// Version of this report's serialized schema.
    pub schema_version: u32,
    /// Canonical hash of the analyzed recipe.
    pub recipe_hash: String,
    /// Descriptor of the native generator used for evaluation.
    pub generator: GeneratorDescriptor,
    /// Seed used to evaluate the recipe.
    pub seed: Seed,
    /// Aggregate geometry metrics for the evaluated scene.
    pub metrics: GeometryStats,
    /// Per-object quality reports in evaluated scene order.
    pub objects: Vec<ObjectQuality>,
}

/// Diagnose topology and finite surface metrics without changing the mesh.
///
/// Vertex indices define topology; positions are never welded. Repeated-index
/// and geometrically zero-area triangles are excluded from topology and area.
/// The signed volume is reported only when the mesh is nonempty, closed,
/// consistently wound, edge-manifold, and has no degenerate triangles. Either
/// metric is `None` if its finite result cannot be represented as an `f64`.
///
/// # Errors
///
/// Returns existing mesh validation errors or `InvalidRecipe` when mesh counts
/// exceed the supplied generation limits.
pub fn mesh_quality(mesh: &Mesh, limits: &GenerationLimits) -> Result<MeshQuality> {
    mesh_quality_inner(mesh, limits, None)
}

/// Cancellable form of [`mesh_quality`].
///
/// Cancellation is checked during topology and metric work. Structural mesh
/// validation and the single sort of edge incidences are not interruptible, so
/// cancellation latency includes the time spent in those steps and work since
/// the most recent checkpoint.
///
/// # Errors
///
/// Returns existing mesh validation errors, `InvalidRecipe` when mesh counts
/// exceed generation limits, or `Cancelled` when the token is cancelled.
pub fn mesh_quality_cancellable(
    mesh: &Mesh,
    limits: &GenerationLimits,
    cancellation: &CancellationToken,
) -> Result<MeshQuality> {
    mesh_quality_inner(mesh, limits, Some(cancellation))
}

/// # Errors
///
/// Returns existing mesh validation errors or `InvalidRecipe` when mesh counts
/// exceed the supplied generation limits.
#[allow(clippy::too_many_lines)] // One bounded pass keeps validation and topology state local.
fn mesh_quality_inner(
    mesh: &Mesh,
    limits: &GenerationLimits,
    cancellation: Option<&CancellationToken>,
) -> Result<MeshQuality> {
    validate_quality_mesh(mesh, limits, cancellation)?;
    // One `(edge, face, forward)` entry per side of each nondegenerate face;
    // sorting groups the incidences of an edge in face order.
    let mut faces = collect_face_data(mesh, cancellation)?;

    // The sort is one uninterruptible step; (edge, face) pairs are unique, so
    // the unstable sort is deterministic.
    check(cancellation)?;
    faces.edges.sort_unstable();
    check(cancellation)?;
    let edge_counts = count_edges(
        &faces.edges,
        &mut faces.parents,
        &mut faces.ranks,
        cancellation,
    )?;
    let summary = summarize_quality(&mut faces, edge_counts, cancellation)?;

    check(cancellation)?;
    Ok(MeshQuality {
        schema_version: SCHEMA_VERSION,
        vertices: mesh.positions.len(),
        triangles: mesh.triangles.len(),
        unique_edges: edge_counts.unique,
        boundary_edges: edge_counts.boundary,
        nonmanifold_edges: edge_counts.nonmanifold,
        inconsistent_winding_edges: edge_counts.inconsistent_winding,
        connected_components: summary.connected_components,
        isolated_vertices: summary.isolated_vertices,
        degenerate_triangles: faces.degenerate_triangles,
        surface_area: summary.surface_area,
        signed_volume: summary.signed_volume,
    })
}

struct QualitySummary {
    connected_components: usize,
    isolated_vertices: usize,
    surface_area: Option<f64>,
    signed_volume: Option<f64>,
}

fn summarize_quality(
    faces: &mut FaceData,
    edge_counts: EdgeCounts,
    cancellation: Option<&CancellationToken>,
) -> Result<QualitySummary> {
    let connected_components =
        count_components(&faces.active_faces, &mut faces.parents, cancellation)?;
    let isolated_vertices = faces.used.iter().filter(|&&is_used| !is_used).count();

    let surface_area = faces.area_sum.finish(false, cancellation)?;
    let signed_volume = signed_volume(faces, edge_counts, cancellation)?;
    Ok(QualitySummary {
        connected_components,
        isolated_vertices,
        surface_area,
        signed_volume,
    })
}

fn validate_quality_mesh(
    mesh: &Mesh,
    limits: &GenerationLimits,
    cancellation: Option<&CancellationToken>,
) -> Result<()> {
    check(cancellation)?;
    if mesh.positions.len() > limits.max_vertices {
        return Err(Error::InvalidRecipe(format!(
            "mesh has {} vertices, limit is {}",
            mesh.positions.len(),
            limits.max_vertices
        )));
    }
    if mesh.triangles.len() > limits.max_triangles {
        return Err(Error::InvalidRecipe(format!(
            "mesh has {} triangles, limit is {}",
            mesh.triangles.len(),
            limits.max_triangles
        )));
    }
    // Validate indices and optional attributes before any topology indexing.
    check(cancellation)?;
    if let Some(cancellation) = cancellation {
        mesh.validate_cancellable(cancellation)?;
    } else {
        mesh.validate()?;
    }

    if u32::try_from(mesh.triangles.len()).is_err() {
        return Err(Error::InvalidRecipe(format!(
            "mesh has {} triangles, quality analysis supports at most {}",
            mesh.triangles.len(),
            u32::MAX
        )));
    }
    Ok(())
}

struct FaceData {
    edges: Vec<(u64, u32, bool)>,
    used: Vec<bool>,
    parents: Vec<usize>,
    ranks: Vec<u8>,
    active_faces: Vec<bool>,
    degenerate_triangles: usize,
    area_sum: ScaledSum,
    volume_sum: ScaledSum,
}

fn collect_face_data(mesh: &Mesh, cancellation: Option<&CancellationToken>) -> Result<FaceData> {
    let mut data = FaceData {
        edges: Vec::with_capacity(mesh.triangles.len().saturating_mul(3)),
        used: vec![false; mesh.positions.len()],
        parents: (0..mesh.triangles.len()).collect(),
        ranks: vec![0_u8; mesh.triangles.len()],
        active_faces: vec![false; mesh.triangles.len()],
        degenerate_triangles: 0,
        area_sum: ScaledSum::default(),
        volume_sum: ScaledSum::default(),
    };
    let mut volume_origin = None;
    for (face, triangle) in mesh.triangles.iter().enumerate() {
        periodic_check(cancellation, face)?;
        let [a, b, c] = *triangle;
        data.used[a as usize] = true;
        data.used[b as usize] = true;
        data.used[c as usize] = true;
        if a == b || b == c || c == a {
            data.degenerate_triangles += 1;
            continue;
        }
        let pa = mesh.positions[a as usize];
        let pb = mesh.positions[b as usize];
        let pc = mesh.positions[c as usize];
        let Some(area_term) = triangle_area_term(pa, pb, pc) else {
            data.degenerate_triangles += 1;
            continue;
        };
        data.active_faces[face] = true;
        data.area_sum.add(area_term);
        volume_origin.get_or_insert(pa);
        if let Some(origin) = volume_origin {
            data.volume_sum
                .add_expansion(&tetra_volume_term(origin, pa, pb, pc));
        }
        append_face_edges(&mut data.edges, face, [a, b, c]);
    }
    Ok(data)
}

fn append_face_edges(edges: &mut Vec<(u64, u32, bool)>, face: usize, [a, b, c]: [u32; 3]) {
    let face_id = u32::try_from(face).expect("triangle count checked above");
    for (from, to) in [(a, b), (b, c), (c, a)] {
        let forward = from < to;
        let (low, high) = if forward { (from, to) } else { (to, from) };
        edges.push(((u64::from(low) << 32) | u64::from(high), face_id, forward));
    }
}

#[derive(Clone, Copy)]
struct EdgeCounts {
    unique: usize,
    boundary: usize,
    nonmanifold: usize,
    inconsistent_winding: usize,
}

fn count_edges(
    edges: &[(u64, u32, bool)],
    parents: &mut [usize],
    ranks: &mut [u8],
    cancellation: Option<&CancellationToken>,
) -> Result<EdgeCounts> {
    let mut counts = EdgeCounts {
        unique: 0,
        boundary: 0,
        nonmanifold: 0,
        inconsistent_winding: 0,
    };
    for (index, incidences) in edges.chunk_by(|left, right| left.0 == right.0).enumerate() {
        periodic_check(cancellation, index)?;
        counts.unique += 1;
        let (_, first_face, first_forward) = incidences[0];
        match incidences {
            [_] => counts.boundary += 1,
            [_, (_, _, second_forward)] => {
                if *second_forward == first_forward {
                    counts.inconsistent_winding += 1;
                }
            }
            _ => counts.nonmanifold += 1,
        }
        for &(_, face, _) in &incidences[1..] {
            union(parents, ranks, first_face as usize, face as usize);
        }
    }
    Ok(counts)
}

fn count_components(
    active_faces: &[bool],
    parents: &mut [usize],
    cancellation: Option<&CancellationToken>,
) -> Result<usize> {
    let mut components = 0;
    for (face, active) in active_faces.iter().enumerate() {
        periodic_check(cancellation, face)?;
        if *active && find(parents, face) == face {
            components += 1;
        }
    }
    Ok(components)
}

fn signed_volume(
    faces: &FaceData,
    edges: EdgeCounts,
    cancellation: Option<&CancellationToken>,
) -> Result<Option<f64>> {
    if faces.degenerate_triangles != 0
        || faces.area_sum.is_empty()
        || edges.boundary != 0
        || edges.nonmanifold != 0
        || edges.inconsistent_winding != 0
    {
        return Ok(None);
    }
    Ok(faces
        .volume_sum
        .finish_scaled(true, cancellation)?
        .mul(Scaled::from_f64(1.0 / 6.0))
        .to_f64())
}

fn check(cancellation: Option<&CancellationToken>) -> Result<()> {
    if let Some(token) = cancellation {
        token.check()?;
    }
    Ok(())
}

fn periodic_check(cancellation: Option<&CancellationToken>, index: usize) -> Result<()> {
    if index.is_multiple_of(CHECK_INTERVAL) {
        check(cancellation)?;
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Default)]
struct Scaled {
    fraction: f64,
    residual: f64,
    exponent: i32,
}

impl Scaled {
    fn from_f64(value: f64) -> Self {
        let (fraction, exponent) = decompose(value);
        Self {
            fraction,
            residual: 0.0,
            exponent,
        }
    }

    fn normalized(fraction: f64, residual: f64, exponent: i32) -> Self {
        let (high, low) = two_sum(fraction, residual);
        if high == 0.0 && low == 0.0 {
            return Self::default();
        }
        let (high, low) = if high == 0.0 { (low, 0.0) } else { (high, low) };
        let (_, adjustment) = decompose(high);
        Self {
            fraction: scale_pow2(high, -adjustment),
            residual: scale_pow2(low, -adjustment),
            exponent: exponent + adjustment,
        }
    }

    fn is_zero(self) -> bool {
        self.fraction == 0.0 && self.residual == 0.0
    }

    fn add(self, other: Self) -> Self {
        if self.is_zero() {
            return other;
        }
        if other.is_zero() {
            return self;
        }
        if self.exponent >= other.exponent {
            let shift = other.exponent - self.exponent;
            let (high, low) = add_expansions(
                self.fraction,
                self.residual,
                scale_pow2(other.fraction, shift),
                scale_pow2(other.residual, shift),
            );
            Self::normalized(high, low, self.exponent)
        } else {
            let shift = self.exponent - other.exponent;
            let (high, low) = add_expansions(
                other.fraction,
                other.residual,
                scale_pow2(self.fraction, shift),
                scale_pow2(self.residual, shift),
            );
            Self::normalized(high, low, other.exponent)
        }
    }

    fn mul(self, other: Self) -> Self {
        // Each component product needs its own FMA residual. In particular,
        // translated coordinate differences can have nonzero low components;
        // dropping either cross-product residual loses determinant bits after
        // cancellation even when the leading product residual is retained.
        let (high, low) = two_product(self.fraction, other.fraction);
        let (cross_high, cross_low) = two_product(self.fraction, other.residual);
        let (other_high, other_low) = two_product(self.residual, other.fraction);
        let (tail_high, tail_low) = two_product(self.residual, other.residual);
        let (high, low) = add_expansions(high, low, cross_high, cross_low);
        let (high, low) = add_expansions(high, low, other_high, other_low);
        let (high, low) = add_expansions(high, low, tail_high, tail_low);
        Self::normalized(high, low, self.exponent + other.exponent)
    }

    fn to_f64(self) -> Option<f64> {
        if self.is_zero() {
            return Some(0.0);
        }
        // Keep the exponent split until output. Overflow or rounding all the
        // way to zero means the public metric is not representable.
        let value = scale_pow2(self.fraction + self.residual, self.exponent);
        (value.is_finite() && value != 0.0).then_some(value)
    }
}

// A coordinate difference has at most two terms. A cross component has at
// most 2*2*2=8 product terms per side (16 total); a triple product has at
// most 2*16*2=64 terms per axis (192 total).
const MAX_EXPANSION_TERMS: usize = 192;

/// Sparse exponent-tagged expansion that retains every exact scalar tail.
///
/// Terms live on the heap and grow on demand: most expansions hold a handful
/// of terms, and a fixed `MAX_EXPANSION_TERMS` array made every operation zero
/// and copy 4.6 KB.
#[derive(Clone, Default)]
struct Expansion {
    terms: Vec<Scaled>,
}

impl Expansion {
    fn from_f64(value: f64) -> Self {
        let mut expansion = Self::default();
        expansion.add_term(Scaled::from_f64(value));
        expansion
    }

    fn add_term(&mut self, term: Scaled) {
        if term.is_zero() {
            return;
        }
        // `Expansion` terms are scalar components. Splitting here prevents a
        // caller's two-component `Scaled` from hiding a third same-bin tail.
        for value in [term.fraction, term.residual] {
            if value == 0.0 {
                continue;
            }
            assert!(
                self.terms.len() < MAX_EXPANSION_TERMS,
                "bounded determinant expansion"
            );
            self.terms.push(Scaled {
                fraction: value,
                residual: 0.0,
                exponent: term.exponent,
            });
        }
    }

    fn add_expansion(&mut self, other: &Self, negative: bool) {
        for term in &other.terms {
            let mut term = *term;
            if negative {
                term.fraction = -term.fraction;
                term.residual = -term.residual;
            }
            self.add_term(term);
        }
    }

    fn sub(self, other: &Self) -> Self {
        let mut result = self;
        result.add_expansion(other, true);
        result
    }

    fn mul(&self, other: &Self) -> Self {
        let mut result = Self::default();
        for left in &self.terms {
            for right in &other.terms {
                let exponent = left.exponent + right.exponent;
                let (product, residual) = two_product(left.fraction, right.fraction);
                result.add_term(Scaled::normalized(product, 0.0, exponent));
                result.add_term(Scaled::normalized(residual, 0.0, exponent));
            }
        }
        result
    }

    fn collapse(&self) -> Scaled {
        let mut terms = self.terms.clone();
        terms.sort_by_key(|term| Reverse(term.exponent));
        terms
            .iter()
            .fold(Scaled::default(), |sum, term| sum.add(*term))
    }
}

fn two_sum(left: f64, right: f64) -> (f64, f64) {
    let sum = left + right;
    let right_virtual = sum - left;
    let error = (left - (sum - right_virtual)) + (right - right_virtual);
    (sum, error)
}

fn two_product(left: f64, right: f64) -> (f64, f64) {
    let product = left * right;
    (product, left.mul_add(right, -product))
}

fn add_expansions(a: f64, b: f64, c: f64, d: f64) -> (f64, f64) {
    let (sum, error) = two_sum(a, c);
    let (tail, tail_error) = two_sum(b, d);
    let (error, tail_residual) = two_sum(error, tail);
    let (high, low) = two_sum(sum, error);
    let (low, residual) = two_sum(low, tail_residual);
    let (low, tail_error) = two_sum(low, tail_error);
    let (high, low) = two_sum(high, low);
    (high, low + residual + tail_error)
}

// The masked mantissa is at most 52 bits and therefore exactly representable.
#[allow(clippy::cast_precision_loss)]
fn decompose(value: f64) -> (f64, i32) {
    if value == 0.0 {
        return (0.0, 0);
    }
    let bits = value.abs().to_bits();
    let encoded_exponent = ((bits >> 52) & 0x7ff) as i32;
    let mantissa = bits & ((1_u64 << 52) - 1);
    let (fraction, exponent) = if encoded_exponent != 0 {
        (
            0.5 + mantissa as f64 * 2.0_f64.powi(-53),
            encoded_exponent - 1022,
        )
    } else {
        let leading_zeros =
            i32::try_from(mantissa.leading_zeros()).expect("u64 leading zero count fits in i32");
        let highest = 63 - leading_zeros;
        (mantissa as f64 * 2.0_f64.powi(-highest - 1), highest - 1073)
    };
    (fraction.copysign(value), exponent)
}

fn scale_pow2(mut value: f64, mut exponent: i32) -> f64 {
    while exponent > 1023 {
        value *= 2.0_f64.powi(1023);
        exponent -= 1023;
        if !value.is_finite() {
            return value;
        }
    }
    while exponent < -1022 {
        value *= 2.0_f64.powi(-1022);
        exponent += 1022;
        if value == 0.0 {
            return value;
        }
    }
    value * 2.0_f64.powi(exponent)
}

fn vector_difference(a: [f64; 3], b: [f64; 3]) -> [Expansion; 3] {
    array::from_fn(|axis| Expansion::from_f64(a[axis]).sub(&Expansion::from_f64(b[axis])))
}

fn vector_difference_axis(a: [f64; 3], b: [f64; 3], axis: usize) -> Expansion {
    Expansion::from_f64(a[axis]).sub(&Expansion::from_f64(b[axis]))
}

fn cross(left: &[Expansion; 3], right: &[Expansion; 3]) -> [Expansion; 3] {
    [
        left[1].mul(&right[2]).sub(&left[2].mul(&right[1])),
        left[2].mul(&right[0]).sub(&left[0].mul(&right[2])),
        left[0].mul(&right[1]).sub(&left[1].mul(&right[0])),
    ]
}

fn scaled_norm(vector: [Expansion; 3]) -> Scaled {
    let collapsed = vector.map(|component| component.collapse());
    let Some(exponent) = collapsed
        .iter()
        .filter(|value| !value.is_zero())
        .map(|value| value.exponent)
        .max()
    else {
        return Scaled::default();
    };
    let x = scale_pow2(collapsed[0].fraction, collapsed[0].exponent - exponent)
        + scale_pow2(collapsed[0].residual, collapsed[0].exponent - exponent);
    let y = scale_pow2(collapsed[1].fraction, collapsed[1].exponent - exponent)
        + scale_pow2(collapsed[1].residual, collapsed[1].exponent - exponent);
    let z = scale_pow2(collapsed[2].fraction, collapsed[2].exponent - exponent)
        + scale_pow2(collapsed[2].residual, collapsed[2].exponent - exponent);
    Scaled::normalized(x.hypot(y).hypot(z), 0.0, exponent)
}

fn triangle_area_term(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> Option<Scaled> {
    let ab = vector_difference(b, a);
    let ac = vector_difference(c, a);
    let cross = cross(&ab, &ac);
    let norm = scaled_norm(cross);
    (!norm.is_zero()).then(|| norm.mul(Scaled::from_f64(0.5)))
}

fn tetra_volume_term(origin: [f64; 3], a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> Expansion {
    let mut volume = Expansion::default();
    for axis in 0..3 {
        let next_axis = (axis + 1) % 3;
        let last_axis = (axis + 2) % 3;
        let first = vector_difference_axis(b, origin, next_axis)
            .mul(&vector_difference_axis(c, origin, last_axis));
        let second = vector_difference_axis(b, origin, last_axis)
            .mul(&vector_difference_axis(c, origin, next_axis));
        let cross_component = first.sub(&second);
        let determinant_term = vector_difference_axis(a, origin, axis).mul(&cross_component);
        volume.add_expansion(&determinant_term, false);
    }
    // Keep determinants unscaled while faces are accumulated. Dividing every
    // term separately would introduce rounding before large signed terms
    // cancel, which can erase a small but representable enclosed volume.
    volume
}

#[derive(Clone, Copy, Default)]
struct Compensated {
    sum: f64,
    correction: f64,
}

#[derive(Default)]
struct ScaledSum {
    // IEEE input exponents bound this ordered map independently of face count.
    bins: BTreeMap<i32, Compensated>,
}

impl ScaledSum {
    fn add(&mut self, term: Scaled) {
        if term.is_zero() {
            return;
        }
        let bin = self.bins.entry(term.exponent).or_default();
        for value in [term.fraction, term.residual] {
            let adjusted = value - bin.correction;
            let next = bin.sum + adjusted;
            bin.correction = (next - bin.sum) - adjusted;
            bin.sum = next;
        }
    }

    fn add_expansion(&mut self, expansion: &Expansion) {
        for term in &expansion.terms {
            self.add(*term);
        }
    }

    fn is_empty(&self) -> bool {
        self.bins.is_empty()
    }

    fn finish(
        &self,
        signed: bool,
        cancellation: Option<&CancellationToken>,
    ) -> Result<Option<f64>> {
        Ok(self.finish_scaled(signed, cancellation)?.to_f64())
    }

    fn finish_scaled(
        &self,
        signed: bool,
        cancellation: Option<&CancellationToken>,
    ) -> Result<Scaled> {
        let mut sum = Scaled::default();
        // The exponent range is fixed by finite f64 coordinates and metric
        // degree; cancellation remains cooperative even with every bin used.
        for (index, (&exponent, bin)) in self.bins.iter().rev().enumerate() {
            periodic_check(cancellation, index)?;
            sum = sum.add(Scaled::normalized(bin.sum, -bin.correction, exponent));
        }
        if !signed && sum.fraction.is_sign_negative() {
            sum.fraction = -sum.fraction;
            sum.residual = -sum.residual;
        }
        Ok(sum)
    }
}

fn find(parents: &mut [usize], value: usize) -> usize {
    if parents[value] != value {
        parents[value] = find(parents, parents[value]);
    }
    parents[value]
}

fn union(parents: &mut [usize], ranks: &mut [u8], left: usize, right: usize) {
    let left_root = find(parents, left);
    let right_root = find(parents, right);
    if left_root == right_root {
        return;
    }
    match ranks[left_root].cmp(&ranks[right_root]) {
        Ordering::Less => parents[left_root] = right_root,
        Ordering::Greater => parents[right_root] = left_root,
        Ordering::Equal => {
            parents[right_root] = left_root;
            ranks[left_root] += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Expansion, Scaled, add_expansions, scaled_norm};

    #[test]
    fn add_expansions_retains_the_roundoff_residual_sign() {
        // The exact dyadic inputs are 3*2^-7, 2^57, -2^-59, and -3*2^-58.
        // Their low terms sum to 3*2^-7 - 7*2^-59; rounding to f64 gives
        // 0x1.7fffffffffffcp-6, four ulps below 3*2^-7.
        let (high, low) = add_expansions(
            f64::from_bits(0x3f98_0000_0000_0000),
            f64::from_bits(0x4380_0000_0000_0000),
            f64::from_bits(0xbc40_0000_0000_0000),
            -f64::from_bits(0x3c68_0000_0000_0000),
        );
        assert_eq!(
            high.to_bits(),
            0x4380_0000_0000_0000,
            "the large exact term remains the high component"
        );
        assert_eq!(
            low.to_bits(),
            0x3f97_ffff_ffff_fffc,
            "the nonzero two_sum residual must be added to low"
        );
    }

    #[test]
    fn add_expansions_retains_the_tail_error_sign() {
        // The equal large terms 3*2^48 and -3*2^48 cancel. The remainder is
        // 3*2^-6 + 3*2^-58, 1.5 ulps above the base; ties-to-even yields the
        // high value two ulps above it and leaves a low residual of -2^-58.
        let (high, low) = add_expansions(
            f64::from_bits(0x4308_0000_0000_0000),
            f64::from_bits(0x3fa8_0000_0000_0000),
            f64::from_bits(0x3c68_0000_0000_0000),
            -f64::from_bits(0x4308_0000_0000_0000),
        );
        assert_eq!(
            high.to_bits(),
            0x3fa8_0000_0000_0002,
            "ties-to-even rounds the high component two ulps upward"
        );
        assert_eq!(
            low.to_bits(),
            0xbc50_0000_0000_0000,
            "the nonzero tail error must be added to low"
        );
    }

    #[test]
    fn scaled_norm_uses_each_components_own_residual_and_exponent() {
        let vector = [
            Expansion {
                terms: vec![Scaled {
                    fraction: 0.5,
                    residual: 0.25,
                    exponent: 2,
                }],
            },
            Expansion {
                terms: vec![Scaled {
                    fraction: 0.5,
                    residual: 0.125,
                    exponent: 1,
                }],
            },
            Expansion::default(),
        ];
        // The vector is [3, 1.25, 0], whose norm is exactly 3.25. Allow one
        // ulp because the norm uses hypot and platform implementations can vary.
        let norm = scaled_norm(vector)
            .to_f64()
            .expect("the finite test vector has a representable norm");
        assert!(
            (norm - 3.25).abs() <= f64::EPSILON * 2.0,
            "expected norm 3.25 within one ulp, got {norm}"
        );
    }

    #[test]
    fn decompose_returns_a_fraction_in_half_to_one_and_its_exponent() {
        assert_eq!(super::decompose(0.0), (0.0, 0), "zero has exponent zero");
        assert_eq!(super::decompose(1.0), (0.5, 1), "one is a half times two");
        assert_eq!(
            super::decompose(f64::from_bits(1)),
            (0.5, -1073),
            "the smallest subnormal is a half times two to the -1073"
        );
        assert_eq!(
            super::decompose(-6.0),
            (-0.75, 3),
            "the sign stays on the fraction"
        );
    }
}
