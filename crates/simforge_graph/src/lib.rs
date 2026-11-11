//! Versioned, portable geometry graphs with bounded validation and atomic edits.
//!
//! Schema version 1 is a directed acyclic graph of [`Operation`]s whose node
//! identifiers are stable map keys. Validation checks the entire graph,
//! including nodes that cannot be reached from [`Graph::output`]: references,
//! operation parameters, cycles, node and edge counts, and maximum depth all
//! apply globally. In contrast, geometry estimates cover only the output node
//! and its transitive inputs. The native evaluator likewise evaluates only
//! that reachable output closure. Serialized graph, operation, edit, and limit
//! objects reject unknown fields; only schema version 1 is accepted.

use serde::{Deserialize, Serialize};
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::slice;
use thiserror::Error;

/// Current serialized graph schema version.
pub const GRAPH_SCHEMA_VERSION: u32 = 1;
const DEFAULT_MAX_EDGES: usize = 1_000_000;

fn default_max_edges() -> usize {
    DEFAULT_MAX_EDGES
}

/// Limits applied during graph validation.
///
/// Defaults are 100,000 nodes, 1,000,000 input references (edges), depth
/// 100,000, 10,000,000 estimated vertices, and 20,000,000 estimated triangles.
/// Node, edge, and depth limits apply to the entire graph. Geometry limits
/// apply to the estimated output closure, with [`GraphAnalysis`] describing
/// the deterministic topological order and the two output estimates. The
/// estimates are conservative resource bounds for this graph's primitive
/// expansion rules; they are not a promise that a backend will produce exactly
/// that geometry. Cylinder and cone estimates use the larger cylinder topology
/// (`2 * segments + 2` vertices and `4 * segments` triangles) for both shapes.
/// This limit record intentionally supports functional update syntax with
/// [`Default`], for example `GraphLimits { max_nodes: 1, ..Default::default() }`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraphLimits {
    /// Maximum number of nodes, including nodes unreachable from the output.
    pub max_nodes: usize,
    /// Maximum number of input references, counting repeated references and
    /// references on unreachable nodes.
    #[serde(default = "default_max_edges")]
    pub max_edges: usize,
    /// Maximum node depth across the entire graph; primitive nodes have depth
    /// one.
    pub max_depth: usize,
    /// Maximum estimated vertices in the output node's reachable input
    /// closure.
    pub max_vertices: usize,
    /// Maximum estimated triangles in the output node's reachable input
    /// closure.
    pub max_triangles: usize,
}

impl Default for GraphLimits {
    fn default() -> Self {
        Self {
            max_nodes: 100_000,
            max_edges: DEFAULT_MAX_EDGES,
            max_depth: 100_000,
            max_vertices: 10_000_000,
            max_triangles: 20_000_000,
        }
    }
}

/// A versioned geometry DAG. Node keys are stable identifiers.
///
/// The output must name a node in the graph. Every node must have a nonempty
/// identifier, valid parameters, and existing inputs, and the whole graph must
/// be acyclic and within [`GraphLimits`]. Unreachable nodes are still subject
/// to those structural and resource checks.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Graph {
    /// Serialized schema version. Validation currently accepts only version 1.
    pub schema_version: u32,
    /// Operations keyed by nonempty node identifiers. Every input reference,
    /// including references in unreachable nodes, must name a key here.
    pub nodes: BTreeMap<String, Operation>,
    /// Identifier of the node whose reachable inputs define output geometry.
    pub output: String,
}

/// Operations supported by the portable graph contract.
///
/// Primitive dimensions must be finite and positive; grid subdivisions must
/// be nonzero; sphere, cylinder, and cone segments must be at least 3, and
/// sphere rings at least 2. Cylinders and cones are closed and centered on the
/// Z axis; a cone has a bottom rim of `radius` and a top apex. Their graph
/// estimates both use `2 * segments + 2` vertices and `4 * segments` triangles
/// as a conservative bound across backends. Validation does not guarantee
/// that every finite positive dimension is numerically representable by a
/// backend; evaluation can fail for extremely small or large dimensions.
/// Transforms require finite values and nonzero scale components. Join needs
/// at least one input. Noise displacement parameters must be finite. Inputs
/// reference node identifiers; a graph can repeat an input, and each
/// reference counts toward the edge limit. Coordinates use right-handed,
/// Z-up meters; XYZ rotation values are radians.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", deny_unknown_fields)]
#[non_exhaustive]
pub enum Operation {
    /// Axis-aligned box centered on the origin.
    Cube {
        /// Positive X, Y, and Z side lengths in meters.
        size: [f64; 3],
    },
    /// Flat rectangular grid in the XY plane, centered on the origin.
    Grid {
        /// Positive X and Y dimensions in meters.
        size: [f64; 2],
        /// Nonzero X and Y cell counts.
        subdivisions: [u32; 2],
    },
    /// UV sphere centered on the origin, with poles on the Z axis.
    UvSphere {
        /// Positive sphere radius in meters.
        radius: f64,
        /// Number of segments around the equator; at least 3.
        segments: u32,
        /// Number of latitude intervals; at least 2.
        rings: u32,
    },
    /// Closed cylinder centered on the origin along the Z axis.
    Cylinder {
        /// Positive radius of the circular ends in meters.
        radius: f64,
        /// Positive distance between the ends in meters.
        depth: f64,
        /// Number of segments around the circular ends; at least 3.
        segments: u32,
    },
    /// Closed cone centered on the origin along the Z axis, apex at the top.
    Cone {
        /// Positive radius of the bottom rim in meters.
        radius: f64,
        /// Positive distance from the bottom rim to the top apex in meters.
        depth: f64,
        /// Number of segments around the bottom rim; at least 3.
        segments: u32,
    },
    /// Translates, rotates (XYZ Euler) and scales the input geometry.
    Transform {
        /// Identifier of the input node.
        input: String,
        /// Translation in X, Y, and Z meters.
        translation: [f64; 3],
        /// Rotation about X, Y, and Z axes in radians.
        rotation_xyz: [f64; 3],
        /// Nonzero scale factors along X, Y, and Z.
        scale: [f64; 3],
    },
    /// Combines the input geometries in order into one mesh.
    Join {
        /// Input node identifiers in join order. Must be nonempty; repeated
        /// identifiers are allowed and each reference counts toward the edge
        /// limit.
        inputs: Vec<String>,
    },
    /// Moves the input's positions along their normals by a seeded noise field bounded
    /// by `amplitude`.
    NoiseDisplace {
        /// Identifier of the input node.
        input: String,
        /// Finite displacement amplitude in meters.
        amplitude: f64,
        /// Finite frequency scaling the noise coordinate domain.
        frequency: f64,
        /// Operation seed used with the request seed by an evaluator.
        seed: u64,
    },
}

impl Operation {
    fn inputs(&self) -> &[String] {
        match self {
            Self::Cube { .. }
            | Self::Grid { .. }
            | Self::UvSphere { .. }
            | Self::Cylinder { .. }
            | Self::Cone { .. } => &[],
            Self::Transform { input, .. } | Self::NoiseDisplace { input, .. } => {
                slice::from_ref(input)
            }
            Self::Join { inputs } => inputs,
        }
    }

    fn validate_parameters(&self, node: &str) -> Result<(), GraphError> {
        match self {
            Self::Cube { size } => positive_sizes(node, size, &[]),
            Self::Grid { size, subdivisions } => positive_sizes(node, size, subdivisions),
            Self::UvSphere {
                radius,
                segments,
                rings,
            } => round_primitive(node, [radius], &[(*segments, 3), (*rings, 2)]),
            Self::Cylinder {
                radius,
                depth,
                segments,
            }
            | Self::Cone {
                radius,
                depth,
                segments,
            } => round_primitive(node, [radius, depth], &[(*segments, 3)]),
            Self::Transform {
                translation,
                rotation_xyz,
                scale,
                ..
            } => transform(node, translation, rotation_xyz, scale),
            Self::Join { inputs } if inputs.is_empty() => {
                Err(GraphError::EmptyJoin { node: node.into() })
            }
            Self::Join { .. } => Ok(()),
            Self::NoiseDisplace {
                amplitude,
                frequency,
                ..
            } => all_finite(node, [amplitude, frequency]),
        }
    }
}

/// Reject a NaN or infinite parameter of `node`.
fn all_finite<'a>(node: &str, values: impl IntoIterator<Item = &'a f64>) -> Result<(), GraphError> {
    if values.into_iter().all(|value| value.is_finite()) {
        Ok(())
    } else {
        Err(GraphError::NonFinite { node: node.into() })
    }
}

/// Finite transform components with a nonzero scale.
fn transform(
    node: &str,
    translation: &[f64; 3],
    rotation_xyz: &[f64; 3],
    scale: &[f64; 3],
) -> Result<(), GraphError> {
    all_finite(node, translation.iter().chain(rotation_xyz).chain(scale))?;
    if scale.contains(&0.0) {
        return Err(GraphError::ZeroScale { node: node.into() });
    }
    Ok(())
}

/// Finite positive sizes and nonzero cell counts.
fn positive_sizes(node: &str, size: &[f64], cells: &[u32]) -> Result<(), GraphError> {
    all_finite(node, size)?;
    if size.iter().any(|value| *value <= 0.0) || cells.contains(&0) {
        return Err(GraphError::InvalidSize { node: node.into() });
    }
    Ok(())
}

/// Finite positive dimensions and tessellation counts, each given with its minimum.
fn round_primitive<const N: usize>(
    node: &str,
    dimensions: [&f64; N],
    counts: &[(u32, u32)],
) -> Result<(), GraphError> {
    all_finite(node, dimensions)?;
    if dimensions.iter().any(|value| **value <= 0.0)
        || counts.iter().any(|(count, minimum)| count < minimum)
    {
        return Err(GraphError::InvalidPrimitive { node: node.into() });
    }
    Ok(())
}

/// Validation results in deterministic node order.
///
/// [`Self::order`] contains every graph node in stable topological order, and
/// [`Self::depth`] is the maximum depth across every node (primitive depth is
/// one). [`Self::estimated_vertices`] and [`Self::estimated_triangles`] count
/// only the output node's reachable input closure. Estimates use the graph's
/// primitive expansion rules and do not guarantee backend output geometry.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct GraphAnalysis {
    /// Every node in stable topological order, including unreachable nodes.
    pub order: Vec<String>,
    /// Estimated vertex count for the output's reachable input closure.
    pub estimated_vertices: usize,
    /// Estimated triangle count for the output's reachable input closure.
    pub estimated_triangles: usize,
    /// Maximum depth over every graph node, with primitive nodes at depth one.
    pub depth: usize,
}

#[derive(Clone, Copy)]
struct GeometryEstimate {
    vertices: usize,
    triangles: usize,
}

impl GeometryEstimate {
    /// A grid of `x` by `y` cells, two triangles each.
    fn grid(x: u32, y: u32) -> Option<Self> {
        let x = usize::try_from(x).ok()?;
        let y = usize::try_from(y).ok()?;
        Some(Self {
            vertices: x.checked_add(1)?.checked_mul(y.checked_add(1)?)?,
            triangles: x.checked_mul(y)?.checked_mul(2)?,
        })
    }

    /// A sphere of `rings` latitude intervals (at least two) with two pole vertices.
    fn uv_sphere(segments: u32, rings: u32) -> Option<Self> {
        let segments = usize::try_from(segments).ok()?;
        let rings = usize::try_from(rings).ok()?;
        let body = segments.checked_mul(rings - 1)?;
        Some(Self {
            vertices: body.checked_add(2)?,
            triangles: body.checked_mul(2)?,
        })
    }

    /// A closed cylinder or cone: two rims' worth of vertices plus two centers.
    fn capped(segments: u32) -> Option<Self> {
        let segments = usize::try_from(segments).ok()?;
        Some(Self {
            vertices: segments.checked_mul(2)?.checked_add(2)?,
            triangles: segments.checked_mul(4)?,
        })
    }

    /// The sum of every input reference, repeated inputs included.
    fn joined(inputs: &[String], sizes: &BTreeMap<&str, Self>) -> Option<Self> {
        let empty = Self {
            vertices: 0,
            triangles: 0,
        };
        inputs.iter().try_fold(empty, |sum, input| {
            let item = sizes[input.as_str()];
            Some(Self {
                vertices: sum.vertices.checked_add(item.vertices)?,
                triangles: sum.triangles.checked_add(item.triangles)?,
            })
        })
    }
}

fn estimate_operation(
    id: &str,
    operation: &Operation,
    sizes: &BTreeMap<&str, GeometryEstimate>,
) -> Result<GeometryEstimate, GraphError> {
    let estimate = match operation {
        Operation::Cube { .. } => Some(GeometryEstimate {
            vertices: 8,
            triangles: 12,
        }),
        Operation::Grid {
            subdivisions: [x, y],
            ..
        } => GeometryEstimate::grid(*x, *y),
        Operation::UvSphere {
            segments, rings, ..
        } => GeometryEstimate::uv_sphere(*segments, *rings),
        Operation::Cylinder { segments, .. } | Operation::Cone { segments, .. } => {
            GeometryEstimate::capped(*segments)
        }
        Operation::Transform { input, .. } | Operation::NoiseDisplace { input, .. } => {
            Some(sizes[input.as_str()])
        }
        Operation::Join { inputs } => GeometryEstimate::joined(inputs, sizes),
    };
    estimate.ok_or_else(|| GraphError::Overflow(id.to_owned()))
}

/// A transactional graph mutation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "edit", deny_unknown_fields)]
#[non_exhaustive]
pub enum GraphEdit {
    /// Insert a node whose identifier does not already exist.
    Add {
        /// Identifier to assign to the new node.
        id: String,
        /// Operation stored at the new node.
        operation: Operation,
    },
    /// Replace the operation stored at an existing node.
    Replace {
        /// Identifier of the node to replace.
        id: String,
        /// Replacement operation.
        operation: Operation,
    },
    /// Remove a node. The final candidate graph is validated after all edits,
    /// so dangling references are rejected, while removing the current output
    /// is valid if another edit selects an existing output.
    Remove {
        /// Identifier of the node to remove.
        id: String,
    },
    /// Select the node whose reachable input closure defines output geometry.
    SetOutput {
        /// Identifier of the new output node.
        output: String,
    },
}

/// Graph structure, numeric, and resource-bound failures.
///
/// Validation rejects unsupported schema versions, empty graphs or
/// identifiers, missing output/input references, cycles, invalid or
/// non-finite operation parameters, arithmetic overflow, and configured
/// node, edge, depth, or reachable-output geometry limits.
#[must_use]
#[derive(Clone, Debug, Error, PartialEq, Eq)]
#[non_exhaustive]
pub enum GraphError {
    /// The graph schema version is not supported.
    #[error("unsupported graph schema version {0}")]
    UnsupportedVersion(
        /// Version found in the graph.
        u32,
    ),
    /// The graph has no nodes.
    #[error("graph contains no nodes")]
    EmptyGraph,
    /// The selected output identifier does not name a node.
    #[error("graph output node `{0}` does not exist")]
    MissingOutput(
        /// Missing output node identifier.
        String,
    ),
    /// A node has an empty identifier.
    #[error("node identifier is empty")]
    EmptyIdentifier,
    /// An edit attempted to insert an identifier already in use.
    #[error("node `{0}` already exists")]
    DuplicateNode(
        /// Identifier that already exists.
        String,
    ),
    /// An edit refers to a node that does not exist.
    #[error("node `{0}` does not exist")]
    MissingNode(
        /// Missing node identifier.
        String,
    ),
    /// An operation references a node that does not exist.
    #[error("node `{node}` references missing node `{input}`")]
    MissingInput {
        /// Identifier of the referencing node.
        node: String,
        /// Identifier of the absent input node.
        input: String,
    },
    /// The graph contains a directed cycle.
    #[error("graph contains a cycle")]
    Cycle,
    /// An operation contains a NaN or infinite numeric value.
    #[error("node `{node}` contains non-finite numeric data")]
    NonFinite {
        /// Identifier of the node with non-finite data.
        node: String,
    },
    /// A size is non-positive or a grid subdivision count is zero.
    #[error("node `{node}` has a non-positive size or zero subdivision")]
    InvalidSize {
        /// Identifier of the invalid node.
        node: String,
    },
    /// A primitive has invalid dimensions or tessellation counts.
    #[error("node `{node}` has invalid primitive parameters")]
    InvalidPrimitive {
        /// Identifier of the invalid node.
        node: String,
    },
    /// A transform has a zero scale component.
    #[error("node `{node}` has a zero transform scale")]
    ZeroScale {
        /// Identifier of the invalid transform node.
        node: String,
    },
    /// A join operation has no inputs.
    #[error("join node `{node}` has no inputs")]
    EmptyJoin {
        /// Identifier of the empty join node.
        node: String,
    },
    /// Checked arithmetic overflowed while estimating geometry at a node.
    #[error("resource estimate overflow at node `{0}`")]
    Overflow(
        /// Identifier of the node whose estimate overflowed.
        String,
    ),
    /// The graph contains more nodes than the configured limit.
    #[error("graph has {actual} nodes; limit is {limit}")]
    TooManyNodes {
        /// Number of nodes found.
        actual: usize,
        /// Configured maximum node count.
        limit: usize,
    },
    /// The graph contains more input references than the configured limit.
    #[error("graph has {actual} edges; limit is {limit}")]
    TooManyEdges {
        /// Number of input references found.
        actual: usize,
        /// Configured maximum edge count.
        limit: usize,
    },
    /// Counting input references overflowed `usize`.
    #[error("graph edge count overflow")]
    EdgeCountOverflow,
    /// A node exceeds the configured maximum graph depth.
    #[error("graph depth {actual} exceeds limit {limit}")]
    TooDeep {
        /// Maximum depth found across graph nodes.
        actual: usize,
        /// Configured maximum depth.
        limit: usize,
    },
    /// Estimated output vertices exceed the configured limit.
    #[error("estimated vertex count {actual} exceeds limit {limit}")]
    TooManyVertices {
        /// Estimated vertex count.
        actual: usize,
        /// Configured maximum vertex count.
        limit: usize,
    },
    /// Estimated output triangles exceed the configured limit.
    #[error("estimated triangle count {actual} exceeds limit {limit}")]
    TooManyTriangles {
        /// Estimated triangle count.
        actual: usize,
        /// Configured maximum triangle count.
        limit: usize,
    },
}

impl Graph {
    /// Construct a schema-version-1 graph from nodes and an output identifier.
    ///
    /// This constructor does not validate the graph. Call [`Self::validate`]
    /// with the desired limits before relying on its structure or estimates.
    #[must_use]
    pub fn new(nodes: BTreeMap<String, Operation>, output: impl Into<String>) -> Self {
        Self {
            schema_version: GRAPH_SCHEMA_VERSION,
            nodes,
            output: output.into(),
        }
    }

    /// Construct a graph containing one cube node named `cube`.
    #[must_use]
    pub fn cube(size: [f64; 3]) -> Self {
        Self {
            schema_version: GRAPH_SCHEMA_VERSION,
            nodes: BTreeMap::from([("cube".to_owned(), Operation::Cube { size })]),
            output: "cube".to_owned(),
        }
    }

    /// Validate the entire graph, then estimate expanded geometry at its output.
    ///
    /// Structural checks, node/edge limits, and depth limits include
    /// unreachable nodes. Geometry estimates include only nodes reachable
    /// from `self.output`. Edges count every input reference, including
    /// repeated inputs to a [`Operation::Join`].
    ///
    /// # Errors
    ///
    /// Returns [`GraphError`] when the schema, graph structure, operation
    /// parameters, configured resource limits, or checked geometry estimates
    /// are invalid or exceed their bounds.
    ///
    /// # Panics
    ///
    /// Panics only if an internal lookup disagrees with the graph-derived
    /// dependency or topology maps. This indicates an inconsistency in the
    /// traversal's internal state.
    pub fn validate(&self, limits: &GraphLimits) -> Result<GraphAnalysis, GraphError> {
        self.validate_structure(limits)?;
        let (order, depth) = self.topological_order(limits)?;
        self.estimate_output(order, depth, limits)
    }

    fn validate_structure(&self, limits: &GraphLimits) -> Result<(), GraphError> {
        if self.schema_version != GRAPH_SCHEMA_VERSION {
            return Err(GraphError::UnsupportedVersion(self.schema_version));
        }
        if self.nodes.is_empty() {
            return Err(GraphError::EmptyGraph);
        }
        self.check_counts(limits)?;
        if !self.nodes.contains_key(&self.output) {
            return Err(GraphError::MissingOutput(self.output.clone()));
        }
        self.nodes
            .iter()
            .try_for_each(|(id, op)| self.check_node(id, op))
    }

    /// Node and edge counts against their limits; every input reference is an edge.
    fn check_counts(&self, limits: &GraphLimits) -> Result<(), GraphError> {
        if self.nodes.len() > limits.max_nodes {
            return Err(GraphError::TooManyNodes {
                actual: self.nodes.len(),
                limit: limits.max_nodes,
            });
        }
        let mut edge_count = 0usize;
        for op in self.nodes.values() {
            edge_count = edge_count
                .checked_add(op.inputs().len())
                .ok_or(GraphError::EdgeCountOverflow)?;
            if edge_count > limits.max_edges {
                return Err(GraphError::TooManyEdges {
                    actual: edge_count,
                    limit: limits.max_edges,
                });
            }
        }
        Ok(())
    }

    /// One node's identifier, parameters and input references.
    fn check_node(&self, id: &str, op: &Operation) -> Result<(), GraphError> {
        if id.is_empty() {
            return Err(GraphError::EmptyIdentifier);
        }
        op.validate_parameters(id)?;
        match op
            .inputs()
            .iter()
            .find(|input| !self.nodes.contains_key(*input))
        {
            Some(input) => Err(GraphError::MissingInput {
                node: id.to_owned(),
                input: input.clone(),
            }),
            None => Ok(()),
        }
    }

    /// How many inputs each node still waits for, and which nodes consume each node.
    fn dependencies(&self) -> (BTreeMap<&str, usize>, BTreeMap<&str, Vec<&str>>) {
        let mut remaining = BTreeMap::<&str, usize>::new();
        let mut consumers = BTreeMap::<&str, Vec<&str>>::new();
        for (id, op) in &self.nodes {
            remaining.insert(id.as_str(), op.inputs().len());
            for input in op.inputs() {
                consumers
                    .entry(input.as_str())
                    .or_default()
                    .push(id.as_str());
            }
        }
        (remaining, consumers)
    }

    /// One more than the deepest input of `id`, whose inputs all have depths already.
    fn node_depth(&self, id: &str, depths: &BTreeMap<&str, usize>) -> Result<usize, GraphError> {
        self.nodes[id]
            .inputs()
            .iter()
            .map(|input| depths[input.as_str()])
            .max()
            .unwrap_or_default()
            .checked_add(1)
            .ok_or_else(|| GraphError::Overflow(id.to_owned()))
    }

    fn topological_order(&self, limits: &GraphLimits) -> Result<(Vec<&str>, usize), GraphError> {
        // Kahn's algorithm gives stable order and detects cycles without recursion.
        let (mut remaining, consumers) = self.dependencies();
        let mut ready: BTreeSet<&str> = remaining
            .iter()
            .filter_map(|(id, n)| (*n == 0).then_some(*id))
            .collect();
        let mut order = Vec::with_capacity(self.nodes.len());
        let mut depths = BTreeMap::<&str, usize>::new();
        while let Some(id) = ready.pop_first() {
            depths.insert(id, self.node_depth(id, &depths)?);
            order.push(id);
            for consumer in consumers.get(id).into_iter().flatten() {
                let count = remaining
                    .get_mut(*consumer)
                    .expect("consumer originates in graph");
                *count -= 1;
                if *count == 0 {
                    ready.insert(*consumer);
                }
            }
        }
        if order.len() != self.nodes.len() {
            return Err(GraphError::Cycle);
        }
        let depth = depths.values().copied().max().unwrap_or_default();
        if depth > limits.max_depth {
            return Err(GraphError::TooDeep {
                actual: depth,
                limit: limits.max_depth,
            });
        }
        Ok((order, depth))
    }

    fn estimate_output(
        &self,
        order: Vec<&str>,
        depth: usize,
        limits: &GraphLimits,
    ) -> Result<GraphAnalysis, GraphError> {
        let mut reachable = BTreeSet::new();
        let mut pending = vec![self.output.as_str()];
        while let Some(id) = pending.pop() {
            if reachable.insert(id) {
                pending.extend(self.nodes[id].inputs().iter().map(String::as_str));
            }
        }
        let mut sizes = BTreeMap::<&str, GeometryEstimate>::new();
        for &id in &order {
            if !reachable.contains(id) {
                continue;
            }
            let size = estimate_operation(id, &self.nodes[id], &sizes)?;
            sizes.insert(id, size);
        }
        let estimate = sizes[self.output.as_str()];
        let estimated_vertices = estimate.vertices;
        let estimated_triangles = estimate.triangles;
        if estimated_vertices > limits.max_vertices {
            return Err(GraphError::TooManyVertices {
                actual: estimated_vertices,
                limit: limits.max_vertices,
            });
        }
        if estimated_triangles > limits.max_triangles {
            return Err(GraphError::TooManyTriangles {
                actual: estimated_triangles,
                limit: limits.max_triangles,
            });
        }
        Ok(GraphAnalysis {
            order: order.into_iter().map(str::to_owned).collect(),
            estimated_vertices,
            estimated_triangles,
            depth,
        })
    }

    /// Apply edits to a clone and validate the result.
    ///
    /// Returns the edited graph only if every edit and full-graph validation
    /// succeeds. The original graph is never mutated, including when an edit
    /// or validation fails.
    ///
    /// # Errors
    ///
    /// Returns [`GraphError`] when an edit references a missing or duplicate
    /// node, or the final candidate graph is invalid or outside the configured
    /// limits. The output may be removed when another edit selects a valid
    /// output before final validation.
    pub fn apply(&self, edits: &[GraphEdit], limits: &GraphLimits) -> Result<Self, GraphError> {
        let mut candidate = self.clone();
        for edit in edits {
            candidate.apply_edit(edit)?;
        }
        candidate.validate(limits)?;
        Ok(candidate)
    }

    /// Apply one edit in place, without validating the resulting graph.
    fn apply_edit(&mut self, edit: &GraphEdit) -> Result<(), GraphError> {
        match edit {
            GraphEdit::Add { id, operation } => self.add_node(id, operation),
            GraphEdit::Replace { id, operation } => self.replace_node(id, operation),
            GraphEdit::Remove { id } => self.remove_node(id),
            GraphEdit::SetOutput { output } => {
                self.output.clone_from(output);
                Ok(())
            }
        }
    }

    fn add_node(&mut self, id: &str, operation: &Operation) -> Result<(), GraphError> {
        if id.is_empty() {
            return Err(GraphError::EmptyIdentifier);
        }
        match self.nodes.entry(id.to_owned()) {
            Entry::Vacant(entry) => {
                entry.insert(operation.clone());
                Ok(())
            }
            Entry::Occupied(_) => Err(GraphError::DuplicateNode(id.to_owned())),
        }
    }

    fn replace_node(&mut self, id: &str, operation: &Operation) -> Result<(), GraphError> {
        let node = self
            .nodes
            .get_mut(id)
            .ok_or_else(|| GraphError::MissingNode(id.to_owned()))?;
        node.clone_from(operation);
        Ok(())
    }

    fn remove_node(&mut self, id: &str) -> Result<(), GraphError> {
        self.nodes
            .remove(id)
            .map(drop)
            .ok_or_else(|| GraphError::MissingNode(id.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limits() -> GraphLimits {
        GraphLimits::default()
    }

    #[test]
    fn cube_and_deterministic_topology() {
        let graph = Graph::cube([1.0; 3]);
        let a = graph
            .validate(&limits())
            .expect("valid cube graph should validate");
        let b = graph
            .validate(&limits())
            .expect("repeated validation should succeed");
        assert_eq!(a, b);
        assert_eq!(a.order, ["cube"]);
        assert_eq!(
            (a.estimated_vertices, a.estimated_triangles, a.depth),
            (8, 12, 1)
        );
    }

    #[test]
    fn validates_all_references_cycles_numbers_and_bounds() {
        let mut graph = Graph::cube([1.0; 3]);
        graph.nodes.insert(
            "bad".into(),
            Operation::Transform {
                input: "missing".into(),
                translation: [0.0; 3],
                rotation_xyz: [0.0; 3],
                scale: [1.0; 3],
            },
        );
        assert!(matches!(
            graph.validate(&limits()),
            Err(GraphError::MissingInput { .. })
        ));
        graph.nodes.insert(
            "bad".into(),
            Operation::Transform {
                input: "bad".into(),
                translation: [0.0; 3],
                rotation_xyz: [0.0; 3],
                scale: [1.0; 3],
            },
        );
        assert_eq!(graph.validate(&limits()), Err(GraphError::Cycle));
        graph.nodes.clear();
        graph.nodes.insert(
            "cube".into(),
            Operation::Cube {
                size: [f64::NAN, 1.0, 1.0],
            },
        );
        assert!(matches!(
            graph.validate(&limits()),
            Err(GraphError::NonFinite { .. })
        ));
        let mut limits = limits();
        limits.max_vertices = 7;
        assert!(matches!(
            Graph::cube([1.0; 3]).validate(&limits),
            Err(GraphError::TooManyVertices { .. })
        ));
    }

    #[test]
    fn edge_limit_counts_repeated_and_unreachable_join_inputs() {
        let mut graph = Graph::cube([1.0; 3]);
        for index in 1..5 {
            graph
                .nodes
                .insert(format!("cube-{index}"), Operation::Cube { size: [1.0; 3] });
        }
        graph.nodes.insert(
            "join".into(),
            Operation::Join {
                inputs: (0..5)
                    .map(|index| {
                        if index == 0 {
                            "cube".to_owned()
                        } else {
                            format!("cube-{index}")
                        }
                    })
                    .collect(),
            },
        );
        graph.output = "join".into();
        let mut limits = limits();
        limits.max_edges = 4;
        assert_eq!(
            graph.validate(&limits),
            Err(GraphError::TooManyEdges {
                actual: 5,
                limit: 4,
            })
        );

        graph.output = "cube".into();
        assert_eq!(
            graph.validate(&limits),
            Err(GraphError::TooManyEdges {
                actual: 5,
                limit: 4,
            })
        );

        graph.nodes.insert(
            "join".into(),
            Operation::Join {
                inputs: vec!["cube".into(); 5],
            },
        );
        graph.output = "join".into();
        assert_eq!(
            graph.validate(&limits),
            Err(GraphError::TooManyEdges {
                actual: 5,
                limit: 4,
            })
        );
    }

    #[test]
    fn estimates_only_reachable_output_with_shared_expansion() {
        let mut graph = Graph::cube([1.0; 3]);
        graph.nodes.insert(
            "join".into(),
            Operation::Join {
                inputs: vec!["cube".into(), "cube".into()],
            },
        );
        graph.nodes.insert(
            "unused".into(),
            Operation::Grid {
                size: [1.0; 2],
                subdivisions: [100; 2],
            },
        );
        graph.output = "join".into();
        let analysis = graph
            .validate(&limits())
            .expect("graph with shared inputs should validate");
        assert_eq!(
            (analysis.estimated_vertices, analysis.estimated_triangles),
            (16, 24)
        );
        assert!(analysis.order.contains(&"unused".to_owned()));
    }

    #[test]
    fn primitive_topology_counts_and_overflow_are_checked() {
        let mut graph = Graph::cube([1.0; 3]);
        graph.nodes.insert(
            "grid".into(),
            Operation::Grid {
                size: [2.0; 2],
                subdivisions: [3, 2],
            },
        );
        graph.output = "grid".into();
        let analysis = graph
            .validate(&limits())
            .expect("grid graph should validate");
        assert_eq!(
            (analysis.estimated_vertices, analysis.estimated_triangles),
            (12, 12)
        );

        graph.nodes.insert(
            "sphere".into(),
            Operation::UvSphere {
                radius: 1.0,
                segments: 8,
                rings: 4,
            },
        );
        graph.output = "sphere".into();
        let analysis = graph
            .validate(&limits())
            .expect("sphere graph should validate");
        assert_eq!(
            (analysis.estimated_vertices, analysis.estimated_triangles),
            (26, 48)
        );

        graph.nodes.insert(
            "huge".into(),
            Operation::Grid {
                size: [1.0; 2],
                subdivisions: [u32::MAX; 2],
            },
        );
        graph.output = "huge".into();
        assert!(matches!(
            graph.validate(&limits()),
            Err(GraphError::Overflow(_))
        ));
    }

    #[test]
    fn edit_is_transactional_and_can_commit_valid_changes() {
        let original = Graph::cube([1.0; 3]);
        let edits = [
            GraphEdit::Add {
                id: "next".into(),
                operation: Operation::Transform {
                    input: "cube".into(),
                    translation: [1.0, 0.0, 0.0],
                    rotation_xyz: [0.0; 3],
                    scale: [1.0; 3],
                },
            },
            GraphEdit::SetOutput {
                output: "next".into(),
            },
        ];
        let changed = original
            .apply(&edits, &limits())
            .expect("valid edits should produce a valid graph");
        assert_eq!(changed.output, "next");
        let bad = [
            GraphEdit::Add {
                id: "spare".into(),
                operation: Operation::Cube { size: [1.0; 3] },
            },
            GraphEdit::Remove { id: "cube".into() },
        ];
        assert_eq!(
            original.apply(&bad, &limits()),
            Err(GraphError::MissingOutput("cube".into()))
        );
        assert_eq!(original.output, "cube");
    }

    #[test]
    fn serde_contract_rejects_unknown_fields_and_versions() {
        let graph: Graph = serde_json::from_str(r#"{"schema_version":1,"nodes":{"cube":{"op":"Cube","size":[1.0,1.0,1.0]}},"output":"cube"}"#)
            .expect("valid graph JSON should deserialize");
        assert_eq!(
            graph
                .validate(&limits())
                .expect("deserialized cube graph should validate")
                .estimated_triangles,
            12
        );
        assert!(
            serde_json::from_str::<Graph>(
                r#"{"schema_version":1,"nodes":{},"output":"x","extra":true}"#
            )
            .is_err()
        );
        let mut graph = Graph::cube([1.0; 3]);
        graph.schema_version = 2;
        assert_eq!(
            graph.validate(&limits()),
            Err(GraphError::UnsupportedVersion(2))
        );

        let old_limits: GraphLimits = serde_json::from_str(
            r#"{"max_nodes":10,"max_depth":5,"max_vertices":100,"max_triangles":200}"#,
        )
        .expect("legacy graph limits should deserialize with default edges");
        assert_eq!(old_limits.max_edges, 1_000_000);
    }

    fn node(id: &str, operation: Operation) -> (String, Operation) {
        (id.to_owned(), operation)
    }

    fn moved(input: &str) -> Operation {
        Operation::Transform {
            input: input.into(),
            translation: [0.0; 3],
            rotation_xyz: [0.0; 3],
            scale: [1.0; 3],
        }
    }

    /// A cube, a 2 by 3 grid, a join of both with the grid twice, and that join moved.
    fn joined() -> Graph {
        Graph::new(
            BTreeMap::from([
                node("cube", Operation::Cube { size: [1.0; 3] }),
                node(
                    "grid",
                    Operation::Grid {
                        size: [1.0; 2],
                        subdivisions: [2, 3],
                    },
                ),
                node(
                    "join",
                    Operation::Join {
                        inputs: vec!["cube".into(), "grid".into(), "grid".into()],
                    },
                ),
                node("moved", moved("join")),
            ]),
            "moved",
        )
    }

    #[test]
    fn estimates_sum_every_join_reference_and_depth_counts_levels() {
        let analysis = joined()
            .validate(&limits())
            .expect("the joined graph is valid");
        // Grid: 3 x 4 vertices and 2 x 3 cells of two triangles; the join counts it twice.
        assert_eq!(
            (analysis.estimated_vertices, analysis.estimated_triangles),
            (8 + 12 + 12, 12 + 12 + 12)
        );
        assert_eq!(analysis.depth, 3, "primitive, join, transform");
        assert_eq!(analysis.order, ["cube", "grid", "join", "moved"]);
    }

    #[test]
    fn each_limit_admits_its_exact_value_and_rejects_one_less() {
        let graph = joined();
        let exact = GraphLimits {
            max_nodes: 4,
            max_edges: 4,
            max_depth: 3,
            max_vertices: 32,
            max_triangles: 36,
        };
        graph
            .validate(&exact)
            .expect("limits equal to the graph's own counts admit it");
        let rejected = |limits: GraphLimits| graph.validate(&limits).expect_err("one less rejects");
        assert_eq!(
            rejected(GraphLimits {
                max_nodes: 3,
                ..exact
            }),
            GraphError::TooManyNodes {
                actual: 4,
                limit: 3
            }
        );
        assert_eq!(
            rejected(GraphLimits {
                max_edges: 3,
                ..exact
            }),
            GraphError::TooManyEdges {
                actual: 4,
                limit: 3
            }
        );
        assert_eq!(
            rejected(GraphLimits {
                max_depth: 2,
                ..exact
            }),
            GraphError::TooDeep {
                actual: 3,
                limit: 2
            }
        );
        assert_eq!(
            rejected(GraphLimits {
                max_vertices: 31,
                ..exact
            }),
            GraphError::TooManyVertices {
                actual: 32,
                limit: 31
            }
        );
        assert_eq!(
            rejected(GraphLimits {
                max_triangles: 35,
                ..exact
            }),
            GraphError::TooManyTriangles {
                actual: 36,
                limit: 35
            }
        );
    }

    #[test]
    fn primitive_parameters_are_checked_at_their_boundaries() {
        let check = |operation: Operation| {
            Graph::new(BTreeMap::from([node("n", operation)]), "n")
                .validate(&limits())
                .map(|_| ())
        };
        let invalid_size = Err(GraphError::InvalidSize { node: "n".into() });
        let invalid_primitive = Err(GraphError::InvalidPrimitive { node: "n".into() });
        assert_eq!(
            check(Operation::Cube {
                size: [1.0, 0.0, 1.0]
            }),
            invalid_size,
            "a zero size is not positive"
        );
        assert_eq!(
            check(Operation::Grid {
                size: [1.0; 2],
                subdivisions: [1, 0]
            }),
            invalid_size,
            "zero cells with a positive size"
        );
        assert_eq!(
            check(Operation::Grid {
                size: [1.0; 2],
                subdivisions: [1, 1]
            }),
            Ok(()),
            "one cell each way is the smallest grid"
        );
        let sphere = |segments, rings| Operation::UvSphere {
            radius: 1.0,
            segments,
            rings,
        };
        assert_eq!(check(sphere(3, 2)), Ok(()), "the smallest sphere");
        assert_eq!(check(sphere(2, 2)), invalid_primitive);
        assert_eq!(check(sphere(3, 1)), invalid_primitive);
        let cone = |radius, depth, segments| Operation::Cone {
            radius,
            depth,
            segments,
        };
        assert_eq!(check(cone(1.0, 1.0, 3)), Ok(()), "the smallest cone");
        assert_eq!(check(cone(1.0, 1.0, 2)), invalid_primitive);
        assert_eq!(check(cone(0.0, 1.0, 3)), invalid_primitive);
        assert_eq!(check(cone(1.0, 0.0, 3)), invalid_primitive);
    }

    #[test]
    fn edits_name_the_node_they_cannot_apply_to() {
        let graph = Graph::cube([1.0; 3]);
        let cube = Operation::Cube { size: [2.0; 3] };
        let apply = |edit: GraphEdit| graph.apply(&[edit], &limits());
        assert_eq!(
            apply(GraphEdit::Add {
                id: String::new(),
                operation: cube.clone()
            }),
            Err(GraphError::EmptyIdentifier)
        );
        assert_eq!(
            apply(GraphEdit::Add {
                id: "cube".into(),
                operation: cube.clone()
            }),
            Err(GraphError::DuplicateNode("cube".into()))
        );
        assert_eq!(
            apply(GraphEdit::Replace {
                id: "absent".into(),
                operation: cube.clone()
            }),
            Err(GraphError::MissingNode("absent".into()))
        );
        assert_eq!(
            apply(GraphEdit::Remove {
                id: "absent".into()
            }),
            Err(GraphError::MissingNode("absent".into()))
        );
        let replaced = apply(GraphEdit::Replace {
            id: "cube".into(),
            operation: cube.clone(),
        })
        .expect("replacing an existing node succeeds");
        assert_eq!(replaced.nodes["cube"], cube);
        assert_eq!(graph.nodes["cube"], Operation::Cube { size: [1.0; 3] });
    }
}
