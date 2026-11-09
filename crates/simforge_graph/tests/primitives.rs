//! Graph v1 primitives: serde tags, parameter validation and the conservative geometry
//! estimates that limits check, including repeated inputs.

use simforge_graph::{Graph, GraphError, GraphLimits, Operation};
use std::collections::BTreeMap;

fn graph(operation: Operation) -> Graph {
    Graph::new(
        BTreeMap::from([("primitive".to_owned(), operation)]),
        "primitive",
    )
}

fn cylinder(radius: f64, depth: f64, segments: u32) -> Operation {
    Operation::Cylinder {
        radius,
        depth,
        segments,
    }
}

fn cone(radius: f64, depth: f64, segments: u32) -> Operation {
    Operation::Cone {
        radius,
        depth,
        segments,
    }
}

#[test]
fn cylinder_and_cone_use_conservative_checked_bounds() {
    for operation in [cylinder(2.0, 3.0, 5), cone(2.0, 3.0, 5)] {
        let analysis = graph(operation)
            .validate(&GraphLimits::default())
            .expect("valid primitive should validate");
        assert_eq!(
            (
                analysis.estimated_vertices,
                analysis.estimated_triangles,
                analysis.depth
            ),
            (12, 20, 1)
        );
    }

    let limits = GraphLimits {
        max_vertices: 11,
        ..GraphLimits::default()
    };
    assert!(matches!(
        graph(cylinder(1.0, 1.0, 5)).validate(&limits),
        Err(GraphError::TooManyVertices {
            actual: 12,
            limit: 11
        })
    ));

    let limits = GraphLimits {
        max_triangles: 19,
        ..GraphLimits::default()
    };
    assert!(matches!(
        graph(cone(1.0, 1.0, 5)).validate(&limits),
        Err(GraphError::TooManyTriangles {
            actual: 20,
            limit: 19
        })
    ));
}

#[test]
fn primitive_parameters_are_checked_even_when_unreachable() {
    for operation in [
        cylinder(0.0, 1.0, 3),
        cylinder(1.0, -1.0, 3),
        cylinder(1.0, 1.0, 2),
        cone(-1.0, 1.0, 3),
        cone(1.0, 0.0, 3),
        cone(1.0, 1.0, 2),
    ] {
        assert!(
            matches!(
                graph(operation.clone()).validate(&GraphLimits::default()),
                Err(GraphError::InvalidPrimitive { .. })
            ),
            "invalid primitive operation: {operation:?}"
        );
    }

    for operation in [
        cylinder(f64::NAN, 1.0, 3),
        cylinder(1.0, f64::INFINITY, 3),
        cone(f64::NEG_INFINITY, 1.0, 3),
        cone(1.0, f64::NAN, 3),
    ] {
        assert!(
            matches!(
                graph(operation.clone()).validate(&GraphLimits::default()),
                Err(GraphError::NonFinite { .. })
            ),
            "non-finite operation: {operation:?}"
        );
    }

    let mut graph = graph(Operation::Cube { size: [1.0; 3] });
    graph.nodes.insert("unreachable".into(), cone(1.0, 1.0, 2));
    assert!(matches!(
        graph.validate(&GraphLimits::default()),
        Err(GraphError::InvalidPrimitive { node }) if node == "unreachable"
    ));
}

#[test]
fn serde_uses_exact_variant_tags() {
    for (name, expected) in [
        ("Cylinder", cylinder(1.5, 2.5, 12)),
        ("Cone", cone(1.5, 2.5, 12)),
    ] {
        let encoded = serde_json::to_value(&expected).expect("operation should serialize");
        assert_eq!(encoded["op"], name);
        assert_eq!(
            encoded,
            serde_json::json!({"op": name, "radius": 1.5, "depth": 2.5, "segments": 12})
        );
        assert_eq!(
            serde_json::from_value::<Operation>(encoded).expect("operation should deserialize"),
            expected
        );
    }
}

#[test]
fn serde_rejects_inexact_tags_and_extra_fields() {
    for (invalid, expected) in [
        (
            r#"{"op":"cylinder","radius":1.0,"depth":1.0,"segments":3}"#,
            "unknown variant `cylinder`",
        ),
        (
            r#"{"op":"Cylinder","radius":1.0,"depth":1.0,"segments":3,"extra":true}"#,
            "unknown field `extra`",
        ),
        (
            r#"{"op":"Cone","radius":1.0,"depth":1.0,"segments":3,"input":"x"}"#,
            "unknown field `input`",
        ),
    ] {
        let error = serde_json::from_str::<Operation>(invalid).expect_err(invalid);
        assert!(error.to_string().contains(expected), "{invalid}: {error}");
    }
}

#[test]
fn repeated_and_shared_primitive_inputs_expand_per_reference() {
    let mut graph = graph(cylinder(1.0, 2.0, 4));
    graph.nodes.insert(
        "join".into(),
        Operation::Join {
            inputs: vec!["primitive".into(), "primitive".into()],
        },
    );
    graph.output = "join".into();
    let analysis = graph
        .validate(&GraphLimits::default())
        .expect("shared leaf inputs should validate");
    assert_eq!(
        (analysis.estimated_vertices, analysis.estimated_triangles),
        (20, 32)
    );

    graph.nodes.insert("other".into(), cone(1.0, 2.0, 4));
    graph.nodes.insert(
        "join".into(),
        Operation::Join {
            inputs: vec!["primitive".into(), "other".into()],
        },
    );
    let analysis = graph
        .validate(&GraphLimits::default())
        .expect("distinct primitive inputs should validate");
    assert_eq!(
        (analysis.estimated_vertices, analysis.estimated_triangles),
        (20, 32)
    );
}

#[cfg(target_pointer_width = "32")]
#[test]
fn primitive_estimate_overflow_is_reported() {
    assert!(matches!(
        graph(cylinder(1.0, 1.0, u32::MAX)).validate(&GraphLimits::default()),
        Err(GraphError::Overflow(node)) if node == "primitive"
    ));
}
