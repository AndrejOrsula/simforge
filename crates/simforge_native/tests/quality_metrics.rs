//! Public quality-analysis coverage for per-object reports and metric identity.

use simforge_core::{
    AssetKind, AssetRecipe, GenerationLimits, GeometrySource, Mesh, ObjectSpec, Seed,
};

use simforge_native::quality;

fn mesh(positions: &[[f64; 3]], triangles: &[[u32; 3]]) -> Mesh {
    let mut mesh = Mesh::new(positions.to_vec(), triangles.to_vec());
    mesh.normals = vec![[0.0, 0.0, 1.0]; positions.len()];
    mesh
}

fn assert_closed_tetrahedron(quality: &quality::MeshQuality) {
    assert_eq!(
        (quality.vertices, quality.triangles, quality.unique_edges),
        (4, 4, 6),
        "closed tetrahedron index counts"
    );
    assert_eq!(
        quality.boundary_edges, 0,
        "closed tetrahedron boundary edges"
    );
    assert_eq!(
        quality.nonmanifold_edges, 0,
        "closed tetrahedron nonmanifold edges"
    );
    assert_eq!(
        quality.inconsistent_winding_edges, 0,
        "closed tetrahedron winding conflicts"
    );
    assert_eq!(
        quality.connected_components, 1,
        "closed tetrahedron components"
    );
    assert_eq!(
        quality.isolated_vertices, 0,
        "closed tetrahedron isolated vertices"
    );
    assert_eq!(
        quality.degenerate_triangles, 0,
        "closed tetrahedron degenerate faces"
    );
    let area = quality
        .surface_area
        .expect("closed tetrahedron should have surface area");
    let expected_area = 1.5 + 3.0_f64.sqrt() / 2.0;
    assert!(
        (area - expected_area).abs() < 1.0e-15,
        "tetrahedron area was {area}; expected {expected_area}"
    );
    assert_eq!(
        quality.signed_volume,
        Some(1.0 / 6.0),
        "unit right tetrahedron signed volume"
    );
}

fn assert_open_triangle(quality: &quality::MeshQuality) {
    assert_eq!(
        (quality.vertices, quality.triangles, quality.unique_edges),
        (4, 1, 3),
        "open triangle index counts"
    );
    assert_eq!(quality.boundary_edges, 3, "single triangle boundary edges");
    assert_eq!(
        quality.nonmanifold_edges, 0,
        "single triangle nonmanifold edges"
    );
    assert_eq!(
        quality.inconsistent_winding_edges, 0,
        "single triangle winding conflicts"
    );
    assert_eq!(
        quality.connected_components, 1,
        "single triangle components"
    );
    assert_eq!(
        quality.isolated_vertices, 1,
        "fourth open-mesh vertex is unused"
    );
    assert_eq!(
        quality.degenerate_triangles, 0,
        "open triangle is nondegenerate"
    );
    assert_eq!(
        quality.surface_area,
        Some(3.0),
        "3-by-2 right triangle area"
    );
    assert_eq!(
        quality.signed_volume, None,
        "open triangle has no signed volume"
    );
}

#[test]
fn analyze_quality_preserves_object_order_and_per_object_metrics() {
    let tetrahedron = mesh(
        &[
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        ],
        &[[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]],
    );
    let open_triangle = mesh(
        &[
            [4.0, 0.0, 0.0],
            [6.0, 0.0, 0.0],
            [4.0, 3.0, 0.0],
            [9.0, 9.0, 9.0],
        ],
        &[[0, 1, 2]],
    );
    let recipe = AssetRecipe::new(
        "quality-order",
        AssetKind::Model,
        "native",
        vec![
            ObjectSpec::new("closed", GeometrySource::Mesh { mesh: tetrahedron }),
            ObjectSpec::new(
                "open",
                GeometrySource::Mesh {
                    mesh: open_triangle,
                },
            ),
        ],
    );

    let report = simforge_native::analyze_quality(&recipe, Seed(7), &GenerationLimits::default())
        .expect("valid two-object native recipe should produce quality analysis");
    assert_eq!(report.schema_version, 1, "quality analysis schema version");
    assert_eq!(
        report.seed,
        Seed(7),
        "quality analysis should retain its requested seed"
    );
    assert_eq!(report.objects.len(), 2, "quality analysis object count");
    assert_eq!(
        report.objects[0].name, "closed",
        "first report should preserve recipe order"
    );
    assert_eq!(
        report.objects[1].name, "open",
        "second report should preserve recipe order"
    );
    assert_eq!(
        (
            report.metrics.objects,
            report.metrics.vertices,
            report.metrics.triangles
        ),
        (2, 8, 5),
        "aggregate metrics should include both recipe objects"
    );

    assert_closed_tetrahedron(&report.objects[0].quality);
    assert_open_triangle(&report.objects[1].quality);
}

#[test]
fn mesh_quality_covers_signed_volume_limits_and_subnormal_area() {
    let mut inward = mesh(
        &[
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        ],
        &[[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]],
    );
    for triangle in &mut inward.triangles {
        triangle.swap(1, 2);
    }
    let inward_report = quality::mesh_quality(&inward, &GenerationLimits::default())
        .expect("closed inward tetrahedron should produce a quality report");
    assert_eq!(
        inward_report.signed_volume,
        Some(-1.0 / 6.0),
        "inward unit right tetrahedron has negative signed volume"
    );

    let exact_limits = GenerationLimits {
        max_vertices: 3,
        max_triangles: 1,
        ..GenerationLimits::default()
    };
    let triangle = mesh(
        &[[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 3.0, 0.0]],
        &[[0, 1, 2]],
    );
    let limited_report = quality::mesh_quality(&triangle, &exact_limits)
        .expect("mesh at exact vertex and triangle limits should be accepted");
    assert_eq!(
        (limited_report.vertices, limited_report.triangles),
        (3, 1),
        "mesh exactly at generation limits keeps its supplied counts"
    );
    assert_eq!(
        limited_report.surface_area,
        Some(3.0),
        "2-by-3 right triangle area"
    );
}

#[test]
fn subnormal_exponents_and_rotated_cancellation_preserve_area() {
    let least_subnormal = f64::from_bits(1);
    let wide_triangle = mesh(
        &[
            [0.0, 0.0, 0.0],
            [least_subnormal, 0.0, 0.0],
            [0.0, 1.0e308, 0.0],
        ],
        &[[0, 1, 2]],
    );
    let wide_report = quality::mesh_quality(&wide_triangle, &GenerationLimits::default())
        .expect("wide exponent triangle should produce a quality report");
    let expected_area = least_subnormal * 1.0e308 / 2.0;
    let actual_area = wide_report
        .surface_area
        .expect("wide exponent triangle area should be representable");
    assert!(
        (actual_area / expected_area - 1.0).abs() < 1.0e-14,
        "subnormal-by-large triangle area was {actual_area}; expected {expected_area}"
    );

    let least_normal = f64::MIN_POSITIVE;
    let normal_boundary = mesh(
        &[
            [0.0, 0.0, 0.0],
            [least_normal, 0.0, 0.0],
            [0.0, 2.0_f64.powi(1022), 0.0],
        ],
        &[[0, 1, 2]],
    );
    let boundary_report = quality::mesh_quality(&normal_boundary, &GenerationLimits::default())
        .expect("minimum-normal triangle should produce a quality report");
    assert_eq!(
        boundary_report.surface_area,
        Some(0.5),
        "minimum normal times 2^1022 gives triangle area 0.5"
    );

    let twice_subnormal = f64::from_bits(2);
    let subnormal_boundary = mesh(
        &[
            [0.0, 0.0, 0.0],
            [twice_subnormal, 0.0, 0.0],
            [0.0, 1.0e308, 0.0],
        ],
        &[[0, 1, 2]],
    );
    let subnormal_report = quality::mesh_quality(&subnormal_boundary, &GenerationLimits::default())
        .expect("two-unit subnormal triangle should produce a quality report");
    let expected_subnormal_area = least_subnormal * 1.0e308;
    let actual_subnormal_area = subnormal_report
        .surface_area
        .expect("two-unit subnormal triangle area should be representable");
    assert!(
        (actual_subnormal_area / expected_subnormal_area - 1.0).abs() < 1.0e-14,
        "two-unit subnormal area was {actual_subnormal_area}; expected {expected_subnormal_area}"
    );

    let delta = 2.0_f64.powi(-52);
    let rotated_near_cancel = mesh(
        &[
            [0.0, 0.0, 0.0],
            [0.0, 1.0, 1.0 + delta],
            [0.0, 1.0 + delta, 1.0 + 2.0 * delta],
        ],
        &[[0, 1, 2]],
    );
    let rotated_report = quality::mesh_quality(&rotated_near_cancel, &GenerationLimits::default())
        .expect("rotated near-cancelling triangle should produce a quality report");
    assert_eq!(
        rotated_report.surface_area,
        Some(2.0_f64.powi(-105)),
        "near-cancelling cross product retains area after axis rotation"
    );
}

#[test]
fn cross_component_residuals_round_halfway_area_to_even() {
    let negative_half_ulp = -2.0_f64.powi(-53);
    let rotated_triangles = [
        mesh(
            &[
                [0.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [1.0, negative_half_ulp, 0.0],
            ],
            &[[0, 1, 2]],
        ),
        mesh(
            &[
                [0.0, 0.0, 0.0],
                [0.0, 1.0, 1.0],
                [0.0, 1.0, negative_half_ulp],
            ],
            &[[0, 1, 2]],
        ),
        mesh(
            &[
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 1.0],
                [1.0, 0.0, negative_half_ulp],
            ],
            &[[0, 1, 2]],
        ),
    ];
    for (axis, triangle) in rotated_triangles.iter().enumerate() {
        let report = quality::mesh_quality(triangle, &GenerationLimits::default())
            .expect("halfway-area triangle should produce a quality report");
        assert_eq!(
            report.surface_area,
            Some(0.5),
            "cross component {axis} is 1 + 2^-53 and area rounds to even 0.5"
        );
    }
}

#[test]
fn surface_area_sum_rounds_a_low_exponent_halfway_term() {
    let mesh = mesh(
        &[
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [4.0, 0.0, 0.0],
            [6.0, 0.0, 0.0],
            [4.0, 2.0_f64.powi(-53), 0.0],
        ],
        &[[0, 1, 2], [3, 4, 5]],
    );
    let report = quality::mesh_quality(&mesh, &GenerationLimits::default())
        .expect("two separated triangles should produce a quality report");
    assert_eq!(
        report.surface_area,
        Some(1.0),
        "areas 1 and 2^-53 tie halfway and round to even 1.0"
    );
}

#[test]
fn compensated_low_bin_residual_keeps_area_below_the_rounding_tie() {
    let next_area_decrement = f64::from_bits(2.0_f64.powi(-54).to_bits() - 1);
    let mesh = mesh(
        &[
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [4.0, 0.0, 0.0],
            [6.0, 0.0, 0.0],
            [4.0, 2.0_f64.powi(-54), 0.0],
            [8.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
            [8.0, next_area_decrement, 0.0],
        ],
        &[[0, 1, 2], [3, 4, 5], [6, 7, 8]],
    );
    let report = quality::mesh_quality(&mesh, &GenerationLimits::default())
        .expect("three separated triangles should produce a quality report");
    assert_eq!(
        report.surface_area,
        Some(1.0),
        "low-bin compensated sum is just below the 1 + 2^-53 tie"
    );
}

#[test]
fn residual_exponents_follow_their_own_cross_product_axis() {
    let half_ulp_at_one = 2.0_f64.powi(-53);
    let one_ulp_below_one = 1.0 + 2.0_f64.powi(-52);
    let triangles = [
        mesh(
            &[
                [0.0, 0.0, 0.0],
                [0.0, 1.0, one_ulp_below_one],
                [0.0, -half_ulp_at_one, 1.0],
            ],
            &[[0, 1, 2]],
        ),
        mesh(
            &[
                [0.0, 0.0, 0.0],
                [one_ulp_below_one, 0.0, 1.0],
                [1.0, 0.0, -half_ulp_at_one],
            ],
            &[[0, 1, 2]],
        ),
        mesh(
            &[
                [0.0, 0.0, 0.0],
                [1.0, one_ulp_below_one, 0.0],
                [-half_ulp_at_one, 1.0, 0.0],
            ],
            &[[0, 1, 2]],
        ),
    ];
    for (axis, triangle) in triangles.iter().enumerate() {
        let report = quality::mesh_quality(triangle, &GenerationLimits::default())
            .expect("axis-specific residual triangle should produce a report");
        assert_eq!(
            report.surface_area,
            Some(f64::from_bits(0x3fe0_0000_0000_0001)),
            "axis {axis} cross product is just above its half-ulp area tie"
        );
    }
}

#[test]
fn residual_exponents_preserve_large_axis_halfway_metrics() {
    let scale = 2.0_f64.powi(10);
    let one_ulp_above_one = 1.0 + 2.0_f64.powi(-52);
    let small_component = 2.0_f64.powi(-43);
    let expected_area = 2.0_f64.powi(19) + 2.0_f64.powi(-33);
    let x_component = mesh(
        &[
            [0.0, 0.0, 0.0],
            [0.0, scale, scale * one_ulp_above_one],
            [0.0, -small_component, scale],
        ],
        &[[0, 1, 2]],
    );
    let x_report = quality::mesh_quality(&x_component, &GenerationLimits::default())
        .expect("large X cross-component triangle should be diagnosed");
    assert_eq!(
        x_report.surface_area,
        Some(expected_area),
        "large X cross component is just above its area rounding tie"
    );

    let y_component = mesh(
        &[
            [0.0, 0.0, 0.0],
            [scale * one_ulp_above_one, 0.0, scale],
            [scale, 0.0, -small_component],
        ],
        &[[0, 1, 2]],
    );
    let y_report = quality::mesh_quality(&y_component, &GenerationLimits::default())
        .expect("large Y cross-component triangle should be diagnosed");
    assert_eq!(
        y_report.surface_area,
        Some(expected_area),
        "large Y cross component is just above its area rounding tie"
    );
}

#[test]
fn three_axis_cross_components_keep_compensated_area() {
    let epsilon = 2.0_f64.powi(-55);
    let mesh = mesh(
        &[[0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [1.0, -epsilon, 0.25]],
        &[[0, 1, 2]],
    );
    let report = quality::mesh_quality(&mesh, &GenerationLimits::default())
        .expect("three-axis triangle should produce a quality report");
    assert_eq!(
        report.degenerate_triangles, 0,
        "three-axis face is nondegenerate"
    );
    let actual_area = report
        .surface_area
        .expect("three-axis face should have representable area");
    // The norm goes through the platform's `hypot`, which may round either way, so
    // x86_64 and aarch64 differ here by one unit in the last place.
    let expected_area_bits = 0x3fe4_6565_5f12_2ff7_u64;
    assert!(
        actual_area.to_bits().abs_diff(expected_area_bits) <= 1,
        "cross product [0.25+2^-55, 0.75, -(1+2^-55)] has half its norm as area, got {actual_area:e}"
    );
}

#[test]
fn signed_volume_requires_every_face_to_be_nondegenerate() {
    let mesh = mesh(
        &[
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [2.0, 2.0, 2.0],
        ],
        &[[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3], [4, 4, 4]],
    );
    let report = quality::mesh_quality(&mesh, &GenerationLimits::default())
        .expect("closed tetrahedron with one repeated-index face should be diagnosed");
    assert_eq!(report.degenerate_triangles, 1, "repeated-index face count");
    assert_eq!(report.boundary_edges, 0, "tetrahedron remains edge-closed");
    let area = report
        .surface_area
        .expect("tetrahedron should retain finite surface area");
    let expected_area = 1.5 + 3.0_f64.sqrt() / 2.0;
    assert!(
        (area - expected_area).abs() < 1.0e-15,
        "degenerate face changes area to {area}; expected {expected_area}"
    );
    assert_eq!(
        report.signed_volume, None,
        "a degenerate face disqualifies signed volume even when remaining faces close"
    );
}

#[test]
fn repeated_index_faces_are_degenerate_for_each_repeated_pair() {
    let mesh = mesh(
        &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        &[[0, 1, 0], [0, 0, 2]],
    );
    let report = quality::mesh_quality(&mesh, &GenerationLimits::default())
        .expect("faces with a repeated index should be diagnosed");
    assert_eq!(
        report.degenerate_triangles, 2,
        "both repeated-index faces are degenerate"
    );
    assert_eq!(
        report.unique_edges, 0,
        "degenerate faces contribute no edges"
    );
    assert_eq!(
        report.connected_components, 0,
        "degenerate faces form no components"
    );
    assert_eq!(
        report.surface_area,
        Some(0.0),
        "degenerate faces have zero area"
    );
    assert_eq!(
        report.signed_volume, None,
        "degenerate faces prevent signed volume"
    );
}
