//! Native graph evaluation: exact geometry, limits and errors for small graphs.

use std::collections::BTreeMap;

use simforge_core::{GenerationLimits, Seed};
use simforge_graph::{Graph, Operation};
use simforge_native::evaluate_graph;

fn graph(operation: Operation) -> Graph {
    Graph::new(BTreeMap::from([(String::from("out"), operation)]), "out")
}

fn default_limits() -> GenerationLimits {
    GenerationLimits::default()
}

fn assert_close(actual: f64, expected: f64, message: &str) {
    assert!(
        (actual - expected).abs() < 1.0e-14,
        "{message}: expected {expected:?}, got {actual:?}"
    );
}

#[test]
fn grid_positions_uvs_and_triangle_indices_match_cell_layout() {
    let mesh = evaluate_graph(
        &graph(Operation::Grid {
            size: [4.0, 6.0],
            subdivisions: [2, 3],
        }),
        Seed(0),
        &default_limits(),
    )
    .expect("valid 2 by 3 grid should evaluate");

    let expected_positions = [
        [-2.0, -3.0, 0.0],
        [0.0, -3.0, 0.0],
        [2.0, -3.0, 0.0],
        [-2.0, -1.0, 0.0],
        [0.0, -1.0, 0.0],
        [2.0, -1.0, 0.0],
        [-2.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [2.0, 1.0, 0.0],
        [-2.0, 3.0, 0.0],
        [0.0, 3.0, 0.0],
        [2.0, 3.0, 0.0],
    ];
    for (actual, expected) in mesh.positions.iter().zip(expected_positions) {
        for axis in 0..3 {
            assert_close(actual[axis], expected[axis], "grid vertex coordinate");
        }
    }
    let expected_uvs = [
        [0.0, 0.0],
        [0.5, 0.0],
        [1.0, 0.0],
        [0.0, 1.0 / 3.0],
        [0.5, 1.0 / 3.0],
        [1.0, 1.0 / 3.0],
        [0.0, 2.0 / 3.0],
        [0.5, 2.0 / 3.0],
        [1.0, 2.0 / 3.0],
        [0.0, 1.0],
        [0.5, 1.0],
        [1.0, 1.0],
    ];
    for (actual, expected) in mesh.uvs.iter().zip(expected_uvs) {
        for axis in 0..2 {
            assert_close(actual[axis], expected[axis], "grid UV coordinate");
        }
    }
    assert_eq!(
        mesh.triangles,
        [
            [0, 1, 4],
            [0, 4, 3],
            [1, 2, 5],
            [1, 5, 4],
            [3, 4, 7],
            [3, 7, 6],
            [4, 5, 8],
            [4, 8, 7],
            [6, 7, 10],
            [6, 10, 9],
            [7, 8, 11],
            [7, 11, 10],
        ],
        "each grid cell should use its two row-major triangles"
    );
}

#[test]
fn sphere_places_poles_and_ring_and_winds_each_fan() {
    let mesh = evaluate_graph(
        &graph(Operation::UvSphere {
            radius: 2.0,
            segments: 4,
            rings: 2,
        }),
        Seed(0),
        &default_limits(),
    )
    .expect("valid sphere should evaluate");

    assert_eq!(mesh.positions.len(), 6, "sphere has two poles and one ring");
    assert_eq!(mesh.positions[0], [0.0, 0.0, 2.0], "top pole is positive Z");
    assert_close(mesh.positions[1][0], 2.0, "ring starts on positive X");
    assert_close(mesh.positions[1][2], 0.0, "ring starts on the equator");
    assert_close(mesh.positions[2][0], 0.0, "second ring X coordinate");
    assert_close(mesh.positions[2][1], 2.0, "second ring lies on positive Y");
    assert_close(mesh.positions[2][2], 0.0, "second ring lies on the equator");
    assert_close(mesh.positions[3][0], -2.0, "third ring point is negative X");
    assert_close(mesh.positions[3][2], 0.0, "third ring lies on the equator");
    assert_close(
        mesh.positions[4][1],
        -2.0,
        "fourth ring point is negative Y",
    );
    assert_close(mesh.positions[4][2], 0.0, "fourth ring lies on the equator");
    assert_eq!(
        mesh.positions[5],
        [0.0, 0.0, -2.0],
        "bottom pole is negative Z"
    );
    assert_eq!(
        mesh.triangles,
        [
            [0, 1, 2],
            [0, 2, 3],
            [0, 3, 4],
            [0, 4, 1],
            [1, 5, 2],
            [2, 5, 3],
            [3, 5, 4],
            [4, 5, 1],
        ],
        "sphere fans should wrap once with consistent pole indices"
    );
    assert_eq!(
        mesh.normals.len(),
        mesh.positions.len(),
        "sphere has vertex normals"
    );
}

fn cube_triangles_with_offset(offset: u32) -> [[u32; 3]; 12] {
    [
        [0, 3, 2],
        [0, 2, 1],
        [4, 5, 6],
        [4, 6, 7],
        [0, 1, 5],
        [0, 5, 4],
        [1, 2, 6],
        [1, 6, 5],
        [2, 3, 7],
        [2, 7, 6],
        [3, 0, 4],
        [3, 4, 7],
    ]
    .map(|triangle| triangle.map(|index| index + offset))
}

#[test]
fn sphere_non_equatorial_ring_uses_radius_and_latitude_angles() {
    let mesh = evaluate_graph(
        &graph(Operation::UvSphere {
            radius: 2.0,
            segments: 4,
            rings: 4,
        }),
        Seed(0),
        &default_limits(),
    )
    .expect("valid multi-ring sphere should evaluate");

    assert_eq!(
        mesh.positions.len(),
        14,
        "four rings contain three body rings and two poles"
    );
    assert_close(
        mesh.positions[1][0],
        2.0_f64.sqrt(),
        "first ring X uses radius times sine and cosine longitude",
    );
    assert_close(mesh.positions[1][1], 0.0, "first ring starts on positive X");
    assert_close(
        mesh.positions[1][2],
        2.0_f64.sqrt(),
        "first ring height follows its latitude angle",
    );
    assert_close(mesh.positions[4][0], 0.0, "quarter-turn X coordinate");
    assert_close(
        mesh.positions[4][1],
        -2.0_f64.sqrt(),
        "quarter-turn Y coordinate",
    );
    assert_close(
        mesh.positions[4][2],
        2.0_f64.sqrt(),
        "quarter-turn Z coordinate",
    );
}

#[test]
fn duplicate_and_shared_join_inputs_keep_each_mesh_and_offset_indices() {
    let mut nodes = BTreeMap::new();
    nodes.insert(String::from("base"), Operation::Cube { size: [2.0; 3] });
    nodes.insert(
        String::from("shifted"),
        Operation::Transform {
            input: String::from("base"),
            translation: [3.0, 0.0, 0.0],
            rotation_xyz: [0.0; 3],
            scale: [1.0; 3],
        },
    );
    nodes.insert(
        String::from("out"),
        Operation::Join {
            inputs: vec![
                String::from("base"),
                String::from("shifted"),
                String::from("base"),
            ],
        },
    );
    let mesh = evaluate_graph(&Graph::new(nodes, "out"), Seed(0), &default_limits())
        .expect("shared and repeated join inputs should evaluate");

    assert_eq!(
        mesh.positions.len(),
        24,
        "join includes all three input references"
    );
    assert_eq!(
        mesh.triangles.len(),
        36,
        "join includes all three triangle sets"
    );
    assert_eq!(
        &mesh.triangles[..12],
        &cube_triangles_with_offset(0),
        "first cube keeps topology"
    );
    assert_eq!(
        &mesh.triangles[12..24],
        &cube_triangles_with_offset(8),
        "shifted cube offsets indices"
    );
    assert_eq!(
        &mesh.triangles[24..],
        &cube_triangles_with_offset(16),
        "duplicate cube offsets indices again"
    );
    assert_eq!(
        mesh.positions[0],
        [-1.0, -1.0, -1.0],
        "first cube stays at origin"
    );
    assert_eq!(
        mesh.positions[8],
        [2.0, -1.0, -1.0],
        "shifted cube applies translation"
    );
    assert_eq!(
        mesh.positions[16],
        [-1.0, -1.0, -1.0],
        "repeated input preserves original geometry"
    );
}

#[test]
fn noise_displacement_uses_frequency_and_seeded_smooth_interpolation() {
    let mut nodes = BTreeMap::new();
    nodes.insert(String::from("grid"), Operation::Cube { size: [2.0; 3] });
    nodes.insert(
        String::from("out"),
        Operation::NoiseDisplace {
            input: String::from("grid"),
            amplitude: 0.75,
            frequency: 0.25,
            seed: 9,
        },
    );
    let mesh = evaluate_graph(&Graph::new(nodes, "out"), Seed(42), &default_limits())
        .expect("valid noise graph should evaluate");

    assert_eq!(
        mesh.positions.len(),
        8,
        "noise preserves the source vertex count"
    );
    let expected = [
        -0.923_139_619_465_550_9,
        -0.846_279_238_931_101_8,
        -0.846_279_238_931_101_8,
    ];
    for (actual, expected) in mesh.positions[0].iter().zip(expected) {
        assert_close(*actual, expected, "seeded noise vertex coordinate");
    }
    assert_eq!(
        mesh.triangles.len(),
        12,
        "noise preserves the source topology"
    );
}

#[test]
fn shared_noise_input_stays_available_to_later_join() {
    let mut nodes = BTreeMap::new();
    nodes.insert(String::from("base"), Operation::Cube { size: [2.0; 3] });
    nodes.insert(
        String::from("noise"),
        Operation::NoiseDisplace {
            input: String::from("base"),
            amplitude: 0.25,
            frequency: 0.25,
            seed: 3,
        },
    );
    nodes.insert(
        String::from("out"),
        Operation::Join {
            inputs: vec![String::from("base"), String::from("noise")],
        },
    );
    let mesh = evaluate_graph(&Graph::new(nodes, "out"), Seed(8), &default_limits())
        .expect("noise evaluation should retain a shared source for the join");

    assert_eq!(
        mesh.positions.len(),
        16,
        "join keeps source and noise branch meshes"
    );
    assert_eq!(
        mesh.triangles.len(),
        24,
        "join keeps both branch topologies"
    );
    assert_eq!(
        mesh.positions[0],
        [-1.0, -1.0, -1.0],
        "source branch remains intact"
    );
}

#[test]
fn join_keeps_input_for_a_later_graph_consumer() {
    let mut nodes = BTreeMap::new();
    nodes.insert(String::from("base"), Operation::Cube { size: [2.0; 3] });
    nodes.insert(
        String::from("early_join"),
        Operation::Join {
            inputs: vec![String::from("base")],
        },
    );
    nodes.insert(
        String::from("later_transform"),
        Operation::Transform {
            input: String::from("base"),
            translation: [4.0, 0.0, 0.0],
            rotation_xyz: [0.0; 3],
            scale: [1.0; 3],
        },
    );
    nodes.insert(
        String::from("out"),
        Operation::Join {
            inputs: vec![String::from("early_join"), String::from("later_transform")],
        },
    );
    let mesh = evaluate_graph(&Graph::new(nodes, "out"), Seed(0), &default_limits())
        .expect("early join should leave a shared input for its later consumer");

    assert_eq!(mesh.positions.len(), 16, "both graph branches are included");
    assert_eq!(
        mesh.triangles.len(),
        24,
        "both graph branch topologies are included"
    );
    assert_eq!(
        mesh.positions[8],
        [3.0, -1.0, -1.0],
        "later consumer sees original base mesh"
    );
}

#[test]
fn noise_uses_each_axis_and_accepts_only_the_lower_lattice_boundary() {
    let mut nodes = BTreeMap::new();
    nodes.insert(
        String::from("grid"),
        Operation::Grid {
            size: [2.0, 4.0],
            subdivisions: [2, 2],
        },
    );
    nodes.insert(
        String::from("out"),
        Operation::NoiseDisplace {
            input: String::from("grid"),
            amplitude: 0.75,
            frequency: 0.25,
            seed: 9,
        },
    );
    let mesh = evaluate_graph(&Graph::new(nodes, "out"), Seed(42), &default_limits())
        .expect("asymmetric noise coordinates should evaluate");
    assert_close(
        mesh.positions[0][2],
        0.018_838_895_832_918_173,
        "asymmetric seeded noise displacement reference value",
    );

    let lower = -9_223_372_036_854_775_808.0;
    let mut nodes = BTreeMap::new();
    nodes.insert(String::from("base"), Operation::Cube { size: [4096.0; 3] });
    nodes.insert(
        String::from("translated"),
        Operation::Transform {
            input: String::from("base"),
            translation: [lower + 2048.0, 0.0, 0.0],
            rotation_xyz: [0.0; 3],
            scale: [1.0; 3],
        },
    );
    nodes.insert(
        String::from("out"),
        Operation::NoiseDisplace {
            input: String::from("translated"),
            amplitude: 0.0,
            frequency: 1.0,
            seed: 0,
        },
    );
    let lower_mesh = evaluate_graph(&Graph::new(nodes, "out"), Seed(0), &default_limits())
        .expect("inclusive lower lattice boundary should evaluate");
    assert_eq!(
        lower_mesh.positions.len(),
        8,
        "lower boundary keeps all vertices"
    );

    let upper = 9_223_372_036_854_775_808.0;
    let mut nodes = BTreeMap::new();
    nodes.insert(String::from("base"), Operation::Cube { size: [4096.0; 3] });
    nodes.insert(
        String::from("translated"),
        Operation::Transform {
            input: String::from("base"),
            translation: [upper - 2048.0, 0.0, 0.0],
            rotation_xyz: [0.0; 3],
            scale: [1.0; 3],
        },
    );
    nodes.insert(
        String::from("out"),
        Operation::NoiseDisplace {
            input: String::from("translated"),
            amplitude: 0.0,
            frequency: 1.0,
            seed: 0,
        },
    );
    let error = evaluate_graph(&Graph::new(nodes, "out"), Seed(0), &default_limits())
        .expect_err("exclusive upper lattice boundary should fail before conversion");
    assert_eq!(
        error.to_string(),
        "invalid recipe: noise domain exceeds supported lattice range",
        "out-of-range noise errors identify the lattice bound"
    );
}

#[test]
fn join_admits_geometry_at_generation_limits() {
    let mut nodes = BTreeMap::new();
    nodes.insert(String::from("left"), Operation::Cube { size: [1.0; 3] });
    nodes.insert(String::from("right"), Operation::Cube { size: [1.0; 3] });
    nodes.insert(
        String::from("out"),
        Operation::Join {
            inputs: vec![String::from("left"), String::from("right")],
        },
    );
    let mut limits = default_limits();
    limits.max_vertices = 16;
    limits.max_triangles = 24;
    let mesh = evaluate_graph(&Graph::new(nodes, "out"), Seed(0), &limits)
        .expect("joined geometry exactly at both generation limits should evaluate");
    assert_eq!(mesh.positions.len(), 16, "exact vertex limit is admitted");
    assert_eq!(mesh.triangles.len(), 24, "exact triangle limit is admitted");
}

#[test]
fn join_drops_uvs_when_any_input_has_no_uvs_and_keeps_generated_normals() {
    let mut nodes = BTreeMap::new();
    nodes.insert(
        String::from("grid"),
        Operation::Grid {
            size: [1.0; 2],
            subdivisions: [1; 2],
        },
    );
    nodes.insert(String::from("cube"), Operation::Cube { size: [1.0; 3] });
    nodes.insert(
        String::from("out"),
        Operation::Join {
            inputs: vec![String::from("grid"), String::from("cube")],
        },
    );

    let mesh = evaluate_graph(&Graph::new(nodes, "out"), Seed(0), &default_limits())
        .expect("joining meshes with mixed UV availability should evaluate");

    assert!(mesh.uvs.is_empty(), "partial UV data must be discarded");
    assert_eq!(
        mesh.normals.len(),
        mesh.positions.len(),
        "joined output retains generated normals for every vertex"
    );
    assert_eq!(
        mesh.positions.len(),
        12,
        "both input meshes contribute vertices"
    );
    assert_eq!(
        mesh.triangles.len(),
        14,
        "both input meshes contribute triangles"
    );
}

#[test]
fn join_rejects_vertex_limit_exceeded_by_aggregate_of_valid_inputs() {
    let mut nodes = BTreeMap::new();
    nodes.insert(String::from("left"), Operation::Cube { size: [1.0; 3] });
    nodes.insert(String::from("right"), Operation::Cube { size: [1.0; 3] });
    nodes.insert(
        String::from("out"),
        Operation::Join {
            inputs: vec![String::from("left"), String::from("right")],
        },
    );
    let mut limits = default_limits();
    limits.max_vertices = 15;
    limits.max_triangles = 100;

    let error = evaluate_graph(&Graph::new(nodes, "out"), Seed(0), &limits)
        .expect_err("two individually valid cubes exceed the aggregate vertex limit");

    assert!(error.to_string().contains("vertex"), "got {error}");
}

#[test]
fn noise_measures_each_axis_from_its_own_lattice_cell() {
    let mut nodes = BTreeMap::new();
    nodes.insert(
        String::from("grid"),
        Operation::Grid {
            size: [0.5, 0.5],
            subdivisions: [2, 2],
        },
    );
    nodes.insert(
        String::from("moved"),
        Operation::Transform {
            input: String::from("grid"),
            translation: [0.3, 1.4, 2.6],
            rotation_xyz: [0.0; 3],
            scale: [1.0; 3],
        },
    );
    nodes.insert(
        String::from("out"),
        Operation::NoiseDisplace {
            input: String::from("moved"),
            amplitude: 0.75,
            frequency: 1.0,
            seed: 9,
        },
    );
    let mesh = evaluate_graph(&Graph::new(nodes, "out"), Seed(42), &default_limits())
        .expect("noise across different lattice cells should evaluate");
    // The centre vertex lies in lattice cell (0, 1, 2): each axis has its own cell.
    assert_close(
        mesh.positions[4][2] - 2.6,
        0.027_136_387_333_082_546,
        "displacement of a vertex whose axes lie in three different cells",
    );
}

#[test]
fn noise_displaces_a_sphere_along_its_own_normals() {
    let mut nodes = BTreeMap::new();
    nodes.insert(
        String::from("sphere"),
        Operation::UvSphere {
            radius: 1.0,
            segments: 4,
            rings: 3,
        },
    );
    nodes.insert(
        String::from("out"),
        Operation::NoiseDisplace {
            input: String::from("sphere"),
            amplitude: 0.25,
            frequency: 1.0,
            seed: 0,
        },
    );
    let mesh = evaluate_graph(&Graph::new(nodes, "out"), Seed(0), &default_limits())
        .expect("noise on a sphere should evaluate");
    // Analytic sphere normals are radial, so each vertex moves along its own radius and
    // the two tangential ratios of a vertex stay those of the undisplaced sphere.
    for (index, position) in mesh.positions.iter().enumerate() {
        let radius = position
            .iter()
            .map(|value| value * value)
            .sum::<f64>()
            .sqrt();
        assert!(
            (radius - 1.0).abs() <= 0.25 + 1.0e-12,
            "vertex {index} moved by at most the amplitude: radius {radius}"
        );
    }
    let sphere = evaluate_graph(
        &Graph::new(
            BTreeMap::from([(
                String::from("sphere"),
                Operation::UvSphere {
                    radius: 1.0,
                    segments: 4,
                    rings: 3,
                },
            )]),
            "sphere",
        ),
        Seed(0),
        &default_limits(),
    )
    .expect("sphere should evaluate");
    for (index, (moved, original)) in mesh.positions.iter().zip(&sphere.positions).enumerate() {
        let radius = moved.iter().map(|value| value * value).sum::<f64>().sqrt();
        for axis in 0..3 {
            assert_close(
                moved[axis],
                original[axis] * radius,
                &format!("vertex {index} axis {axis} stays on its original radius"),
            );
        }
    }
}
