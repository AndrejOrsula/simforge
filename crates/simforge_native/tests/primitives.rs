use std::collections::BTreeMap;

use simforge_core::{GenerationLimits, Mesh, Seed};
use simforge_graph::{Graph, Operation};

fn evaluate(operation: Operation) -> Mesh {
    let graph = Graph::new(
        BTreeMap::from([("primitive".into(), operation)]),
        "primitive",
    );
    simforge_native::evaluate_graph(&graph, Seed(0), &GenerationLimits::default())
        .expect("valid primitive evaluates")
}

#[expect(
    clippy::float_cmp,
    reason = "cap classification relies on exact copied primitive vertex heights"
)]
fn assert_closed_outward(mesh: &Mesh) {
    let mut edges = BTreeMap::<(u32, u32), usize>::new();
    for &[first_vertex, second_vertex, third_vertex] in &mesh.triangles {
        for (edge_start, edge_end) in [
            (first_vertex, second_vertex),
            (second_vertex, third_vertex),
            (third_vertex, first_vertex),
        ] {
            *edges
                .entry((edge_start.min(edge_end), edge_start.max(edge_end)))
                .or_default() += 1;
        }
        let first_point = mesh.positions[first_vertex as usize];
        let second_point = mesh.positions[second_vertex as usize];
        let third_point = mesh.positions[third_vertex as usize];
        let first_edge = [
            second_point[0] - first_point[0],
            second_point[1] - first_point[1],
            second_point[2] - first_point[2],
        ];
        let second_edge = [
            third_point[0] - first_point[0],
            third_point[1] - first_point[1],
            third_point[2] - first_point[2],
        ];
        let normal = [
            first_edge[1] * second_edge[2] - first_edge[2] * second_edge[1],
            first_edge[2] * second_edge[0] - first_edge[0] * second_edge[2],
            first_edge[0] * second_edge[1] - first_edge[1] * second_edge[0],
        ];
        let center = [
            (first_point[0] + second_point[0] + third_point[0]) / 3.0,
            (first_point[1] + second_point[1] + third_point[1]) / 3.0,
            (first_point[2] + second_point[2] + third_point[2]) / 3.0,
        ];
        let triangle = [first_vertex, second_vertex, third_vertex];
        if (first_point[2] == second_point[2]) && (second_point[2] == third_point[2]) {
            assert!(
                normal[2] * center[2] > 0.0,
                "cap winding should face outward: triangle={triangle:?}, normal={normal:?}, center={center:?}, normal_z*center_z={}",
                normal[2] * center[2]
            );
        } else {
            let radial_dot = normal[0] * center[0] + normal[1] * center[1];
            assert!(
                radial_dot > 0.0,
                "side winding should face away from the primitive axis: triangle={triangle:?}, normal={normal:?}, center={center:?}, radial_dot={radial_dot}"
            );
        }
    }
    assert!(
        edges.values().all(|count| *count == 2),
        "primitive edge incidences should all equal two: triangles={:?}, edge incidences={edges:?}",
        mesh.triangles
    );
    for normal in &mesh.normals {
        assert!(
            normal.iter().all(|component| component.is_finite()),
            "primitive normal contains a non-finite component: {normal:?}"
        );
        let length = normal[0].hypot(normal[1]).hypot(normal[2]);
        assert!(
            (length - 1.0).abs() < 1.0e-12,
            "primitive normal length was {length}"
        );
    }
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "primitive cap classification uses exactly copied vertex heights"
)]
fn cylinder_has_shared_index_closed_topology_and_outward_winding() {
    let segments = 12;
    let mesh = evaluate(Operation::Cylinder {
        radius: 2.0,
        depth: 6.0,
        segments,
    });
    assert_eq!(
        (mesh.positions.len(), mesh.triangles.len()),
        ((2 * segments + 2) as usize, (4 * segments) as usize)
    );
    assert_eq!(mesh.uvs.len(), 0);
    assert_eq!(mesh.normals.len(), mesh.positions.len());
    for point in &mesh.positions {
        let radial = point[0].hypot(point[1]);
        assert!(
            (radial - 2.0).abs() < 1.0e-12 || radial == 0.0,
            "cylinder vertex radial distance was {radial}"
        );
    }
    assert!(
        mesh.positions
            .iter()
            .all(|point| point[2].abs() == 3.0 || point[2] == 0.0),
        "cylinder vertices should lie on the cap planes or center axis"
    );
    assert_closed_outward(&mesh);
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "fixture heights are exactly representable and assert the primitive's exact caps"
)]
fn cone_has_shared_index_closed_topology_and_outward_winding() {
    let segments = 9;
    let mesh = evaluate(Operation::Cone {
        radius: 1.5,
        depth: 4.0,
        segments,
    });
    assert_eq!(
        (mesh.positions.len(), mesh.triangles.len()),
        ((segments + 2) as usize, (2 * segments) as usize)
    );
    assert_eq!(mesh.uvs.len(), 0);
    assert_eq!(mesh.normals.len(), mesh.positions.len());
    for point in &mesh.positions {
        let radial = point[0].hypot(point[1]);
        assert!(
            (radial - 1.5).abs() < 1.0e-12 || radial == 0.0,
            "cone vertex radial distance was {radial}"
        );
    }
    assert!(
        mesh.positions
            .iter()
            .all(|point| point[2] == -2.0 || point[2] == 2.0),
        "cone vertices should lie on the base plane or apex plane"
    );
    assert_closed_outward(&mesh);
}

#[test]
fn primitive_evaluation_is_deterministic_and_enforces_generation_limits() {
    let operation = Operation::Cylinder {
        radius: 1.0,
        depth: 2.0,
        segments: 8,
    };
    let graph = Graph::new(
        BTreeMap::from([("primitive".into(), operation)]),
        "primitive",
    );
    let first = simforge_native::evaluate_graph(&graph, Seed(11), &GenerationLimits::default())
        .expect("valid primitive evaluates");
    let replay = simforge_native::evaluate_graph(&graph, Seed(11), &GenerationLimits::default())
        .expect("valid primitive replays");
    assert_eq!(first, replay);

    let limits = GenerationLimits {
        max_vertices: 17,
        ..GenerationLimits::default()
    };
    assert!(simforge_native::evaluate_graph(&graph, Seed(11), &limits).is_err());
}
