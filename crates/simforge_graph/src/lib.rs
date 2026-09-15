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
use std::collections::{BTreeMap, BTreeSet, btree_map::Entry};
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
/// estimates are resource bounds for this graph's primitive expansion rules;
/// they are not a promise that a backend will produce exactly that geometry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraphLimits {
    pub max_nodes: usize,
    #[serde(default = "default_max_edges")]
    pub max_edges: usize,
    pub max_depth: usize,
    pub max_vertices: usize,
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
pub struct Graph {
    pub schema_version: u32,
    pub nodes: BTreeMap<String, Operation>,
    pub output: String,
}

/// Operations supported by the portable graph contract.
///
/// Primitive dimensions must be finite and positive; grid subdivisions must
/// be nonzero; sphere segments must be at least 3 and rings at least 2.
/// Transforms require finite values and nonzero scale components. Join needs
/// at least one input. Noise displacement parameters must be finite. Inputs
/// reference node identifiers; a graph can repeat an input, and each
/// reference counts toward the edge limit. Coordinates use right-handed,
/// Z-up meters; XYZ rotation values are radians.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", deny_unknown_fields)]
pub enum Operation {
    Cube {
        size: [f64; 3],
    },
    Grid {
        size: [f64; 2],
        subdivisions: [u32; 2],
    },
    UvSphere {
        radius: f64,
        segments: u32,
        rings: u32,
    },
    Transform {
        input: String,
        translation: [f64; 3],
        rotation_xyz: [f64; 3],
        scale: [f64; 3],
    },
    Join {
        inputs: Vec<String>,
    },
    NoiseDisplace {
        input: String,
        amplitude: f64,
        frequency: f64,
        seed: u64,
    },
}

impl Operation {
    fn inputs(&self) -> &[String] {
        match self {
            Self::Cube { .. } | Self::Grid { .. } | Self::UvSphere { .. } => &[],
            Self::Transform { input, .. } | Self::NoiseDisplace { input, .. } => {
                std::slice::from_ref(input)
            }
            Self::Join { inputs } => inputs,
        }
    }

    fn validate_parameters(&self, node: &str) -> Result<(), GraphError> {
        let finite = |v: f64| v.is_finite();
        match self {
            Self::Cube { size } => {
                if !size.iter().copied().all(finite) {
                    return Err(GraphError::NonFinite { node: node.into() });
                }
                if size.iter().any(|v| *v <= 0.0) {
                    return Err(GraphError::InvalidSize { node: node.into() });
                }
            }
            Self::Grid { size, subdivisions } => {
                if !size.iter().copied().all(finite) {
                    return Err(GraphError::NonFinite { node: node.into() });
                }
                if size.iter().any(|v| *v <= 0.0) || subdivisions.contains(&0) {
                    return Err(GraphError::InvalidSize { node: node.into() });
                }
            }
            Self::UvSphere {
                radius,
                segments,
                rings,
            } => {
                if !finite(*radius) {
                    return Err(GraphError::NonFinite { node: node.into() });
                }
                if *radius <= 0.0 || *segments < 3 || *rings < 2 {
                    return Err(GraphError::InvalidPrimitive { node: node.into() });
                }
            }
            Self::Transform {
                translation,
                rotation_xyz,
                scale,
                ..
            } => {
                if !translation
                    .iter()
                    .chain(rotation_xyz)
                    .chain(scale)
                    .copied()
                    .all(finite)
                {
                    return Err(GraphError::NonFinite { node: node.into() });
                }
                if scale.contains(&0.0) {
                    return Err(GraphError::ZeroScale { node: node.into() });
                }
            }
            Self::Join { inputs } => {
                if inputs.is_empty() {
                    return Err(GraphError::EmptyJoin { node: node.into() });
                }
            }
            Self::NoiseDisplace {
                amplitude,
                frequency,
                ..
            } => {
                if !finite(*amplitude) || !finite(*frequency) {
                    return Err(GraphError::NonFinite { node: node.into() });
                }
            }
        }
        Ok(())
    }
}

/// Validation results in deterministic node order.
///
/// [`Self::order`] contains every graph node in stable topological order, and
/// [`Self::depth`] is the maximum depth across every node (primitive depth is
/// one). [`Self::estimated_vertices`] and [`Self::estimated_triangles`] count
/// only the output node's reachable input closure. Estimates use the graph's
/// primitive expansion rules and do not guarantee backend output geometry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphAnalysis {
    pub order: Vec<String>,
    pub estimated_vertices: usize,
    pub estimated_triangles: usize,
    pub depth: usize,
}

/// A transactional graph mutation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "edit", deny_unknown_fields)]
pub enum GraphEdit {
    Add { id: String, operation: Operation },
    Replace { id: String, operation: Operation },
    Remove { id: String },
    SetOutput { output: String },
}

/// Graph structure, numeric, and resource-bound failures.
///
/// Validation rejects unsupported schema versions, empty graphs or
/// identifiers, missing output/input references, cycles, invalid or
/// non-finite operation parameters, arithmetic overflow, and configured
/// node, edge, depth, or reachable-output geometry limits.
#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum GraphError {
    #[error("unsupported graph schema version {0}")]
    UnsupportedVersion(u32),
    #[error("graph contains no nodes")]
    EmptyGraph,
    #[error("graph output node `{0}` does not exist")]
    MissingOutput(String),
    #[error("node identifier is empty")]
    EmptyIdentifier,
    #[error("node `{0}` already exists")]
    DuplicateNode(String),
    #[error("node `{0}` does not exist")]
    MissingNode(String),
    #[error("node `{node}` references missing node `{input}`")]
    MissingInput { node: String, input: String },
    #[error("graph contains a cycle")]
    Cycle,
    #[error("node `{node}` contains non-finite numeric data")]
    NonFinite { node: String },
    #[error("node `{node}` has a non-positive size or zero subdivision")]
    InvalidSize { node: String },
    #[error("node `{node}` has invalid primitive parameters")]
    InvalidPrimitive { node: String },
    #[error("node `{node}` has a zero transform scale")]
    ZeroScale { node: String },
    #[error("join node `{node}` has no inputs")]
    EmptyJoin { node: String },
    #[error("resource estimate overflow at node `{0}`")]
    Overflow(String),
    #[error("graph has {actual} nodes; limit is {limit}")]
    TooManyNodes { actual: usize, limit: usize },
    #[error("graph has {actual} edges; limit is {limit}")]
    TooManyEdges { actual: usize, limit: usize },
    #[error("graph edge count overflow")]
    EdgeCountOverflow,
    #[error("graph depth {actual} exceeds limit {limit}")]
    TooDeep { actual: usize, limit: usize },
    #[error("estimated vertex count {actual} exceeds limit {limit}")]
    TooManyVertices { actual: usize, limit: usize },
    #[error("estimated triangle count {actual} exceeds limit {limit}")]
    TooManyTriangles { actual: usize, limit: usize },
}

impl Graph {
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
        if !self.nodes.contains_key(&self.output) {
            return Err(GraphError::MissingOutput(self.output.clone()));
        }
        for (id, op) in &self.nodes {
            if id.is_empty() {
                return Err(GraphError::EmptyIdentifier);
            }
            op.validate_parameters(id)?;
            for input in op.inputs() {
                if !self.nodes.contains_key(input) {
                    return Err(GraphError::MissingInput {
                        node: id.clone(),
                        input: input.clone(),
                    });
                }
            }
        }
        Ok(())
    }

    fn topological_order(&self, limits: &GraphLimits) -> Result<(Vec<&str>, usize), GraphError> {
        // Kahn's algorithm gives stable order and detects cycles without recursion.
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
        let mut ready: BTreeSet<&str> = remaining
            .iter()
            .filter_map(|(id, n)| (*n == 0).then_some(*id))
            .collect();
        let mut order = Vec::with_capacity(self.nodes.len());
        let mut depths = BTreeMap::<&str, usize>::new();
        while let Some(id) = ready.pop_first() {
            let op = &self.nodes[id];
            let depth = op
                .inputs()
                .iter()
                .map(|input| depths[input.as_str()])
                .max()
                .unwrap_or(0)
                .checked_add(1)
                .ok_or_else(|| GraphError::Overflow(id.to_owned()))?;
            depths.insert(id, depth);
            order.push(id);
            if let Some(nodes) = consumers.get(id) {
                for consumer in nodes {
                    let count = remaining
                        .get_mut(*consumer)
                        .expect("consumer originates in graph");
                    *count -= 1;
                    if *count == 0 {
                        ready.insert(*consumer);
                    }
                }
            }
        }
        if order.len() != self.nodes.len() {
            return Err(GraphError::Cycle);
        }
        let depth = depths.values().copied().max().unwrap_or(0);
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
        let mut sizes = BTreeMap::<&str, (usize, usize)>::new();
        for &id in &order {
            if !reachable.contains(id) {
                continue;
            }
            let op = &self.nodes[id];
            let size = match op {
                Operation::Cube { .. } => (8, 12),
                Operation::Grid {
                    subdivisions: [x, y],
                    ..
                } => {
                    let x = usize::try_from(*x).map_err(|_| GraphError::Overflow(id.to_owned()))?;
                    let y = usize::try_from(*y).map_err(|_| GraphError::Overflow(id.to_owned()))?;
                    let vertices = x
                        .checked_add(1)
                        .and_then(|a| y.checked_add(1).and_then(|b| a.checked_mul(b)))
                        .ok_or_else(|| GraphError::Overflow(id.to_owned()))?;
                    let triangles = x
                        .checked_mul(y)
                        .and_then(|v| v.checked_mul(2))
                        .ok_or_else(|| GraphError::Overflow(id.to_owned()))?;
                    (vertices, triangles)
                }
                Operation::UvSphere {
                    segments, rings, ..
                } => {
                    let segments = usize::try_from(*segments)
                        .map_err(|_| GraphError::Overflow(id.to_owned()))?;
                    let rings =
                        usize::try_from(*rings).map_err(|_| GraphError::Overflow(id.to_owned()))?;
                    let body = segments
                        .checked_mul(rings - 1)
                        .ok_or_else(|| GraphError::Overflow(id.to_owned()))?;
                    let vertices = body
                        .checked_add(2)
                        .ok_or_else(|| GraphError::Overflow(id.to_owned()))?;
                    let triangles = body
                        .checked_mul(2)
                        .ok_or_else(|| GraphError::Overflow(id.to_owned()))?;
                    (vertices, triangles)
                }
                Operation::Transform { input, .. } | Operation::NoiseDisplace { input, .. } => {
                    sizes[input.as_str()]
                }
                Operation::Join { inputs } => {
                    inputs.iter().try_fold((0usize, 0usize), |acc, input| {
                        let item = sizes[input.as_str()];
                        Ok::<_, GraphError>((
                            acc.0
                                .checked_add(item.0)
                                .ok_or_else(|| GraphError::Overflow(id.to_owned()))?,
                            acc.1
                                .checked_add(item.1)
                                .ok_or_else(|| GraphError::Overflow(id.to_owned()))?,
                        ))
                    })?
                }
            };
            sizes.insert(id, size);
        }
        let (estimated_vertices, estimated_triangles) = sizes[self.output.as_str()];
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
    /// node, removes the output, or leaves the candidate graph invalid or
    /// outside the configured limits.
    pub fn apply(&self, edits: &[GraphEdit], limits: &GraphLimits) -> Result<Self, GraphError> {
        let mut candidate = self.clone();
        for edit in edits {
            match edit {
                GraphEdit::Add { id, operation } => {
                    if id.is_empty() {
                        return Err(GraphError::EmptyIdentifier);
                    }
                    match candidate.nodes.entry(id.clone()) {
                        Entry::Vacant(entry) => {
                            entry.insert(operation.clone());
                        }
                        Entry::Occupied(_) => return Err(GraphError::DuplicateNode(id.clone())),
                    }
                }
                GraphEdit::Replace { id, operation } => match candidate.nodes.entry(id.clone()) {
                    Entry::Occupied(mut entry) => {
                        entry.insert(operation.clone());
                    }
                    Entry::Vacant(_) => return Err(GraphError::MissingNode(id.clone())),
                },
                GraphEdit::Remove { id } => {
                    if candidate.nodes.remove(id).is_none() {
                        return Err(GraphError::MissingNode(id.clone()));
                    }
                }
                GraphEdit::SetOutput { output } => candidate.output.clone_from(output),
            }
        }
        candidate.validate(limits)?;
        Ok(candidate)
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
}
