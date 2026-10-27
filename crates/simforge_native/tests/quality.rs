use simforge_core::{CancellationToken, GenerationLimits, Mesh};

fn mesh(positions: &[[f64; 3]], triangles: &[[u32; 3]]) -> Mesh {
    Mesh::new(positions.to_vec(), triangles.to_vec())
}

fn limits() -> GenerationLimits {
    GenerationLimits::default()
}

fn tetrahedron() -> Mesh {
    mesh(
        &[
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        ],
        &[[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]],
    )
}

#[test]
fn closed_tetrahedron_has_oriented_volume_and_expected_counts() {
    let report = simforge_native::quality::mesh_quality(&tetrahedron(), &limits())
        .expect("valid tetrahedron should produce a quality report");
    assert_eq!(report.schema_version, 1);
    assert_eq!(
        (report.vertices, report.triangles, report.unique_edges),
        (4, 4, 6)
    );
    assert_eq!(report.boundary_edges, 0);
    assert_eq!(report.nonmanifold_edges, 0);
    assert_eq!(report.inconsistent_winding_edges, 0);
    assert_eq!(report.connected_components, 1);
    assert!(
        (report
            .surface_area
            .expect("closed tetrahedron should have finite surface area")
            - 2.366_025_403_784_438_4)
            .abs()
            < 1e-15,
        "tetrahedron surface area was {:?}",
        report.surface_area
    );
    assert!(
        (report
            .signed_volume
            .expect("closed oriented tetrahedron should have signed volume")
            - 1.0 / 6.0)
            .abs()
            < 1e-15,
        "tetrahedron signed volume was {:?}",
        report.signed_volume
    );
}

#[test]
fn open_nonmanifold_and_same_direction_edges_are_diagnosed() {
    let open = mesh(
        &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        &[[0, 1, 2]],
    );
    let report = simforge_native::quality::mesh_quality(&open, &limits())
        .expect("valid open triangle should produce a quality report");
    assert_eq!(report.boundary_edges, 3);
    assert_eq!(report.signed_volume, None);

    let nonmanifold = mesh(
        &[
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, -1.0, 0.0],
            [0.0, 0.0, 1.0],
        ],
        &[[0, 1, 2], [1, 0, 3], [0, 1, 4]],
    );
    let report = simforge_native::quality::mesh_quality(&nonmanifold, &limits())
        .expect("valid nonmanifold mesh should produce a quality report");
    assert_eq!(report.nonmanifold_edges, 1);
    assert_eq!(report.connected_components, 1);

    let same_direction = mesh(
        &[
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, -1.0, 0.0],
        ],
        &[[0, 1, 2], [0, 1, 3]],
    );
    let report = simforge_native::quality::mesh_quality(&same_direction, &limits())
        .expect("valid same-direction faces should produce a quality report");
    assert_eq!(report.inconsistent_winding_edges, 1);
    assert_eq!(report.signed_volume, None);
}

#[test]
fn degenerate_disconnected_seamed_and_unused_vertices_follow_index_topology() {
    let input = mesh(
        &[
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0], // coincident seam vertex remains a distinct index
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [3.0, 0.0, 0.0],
            [4.0, 0.0, 0.0],
            [3.0, 1.0, 0.0],
            [6.0, 0.0, 0.0],
            [7.0, 0.0, 0.0],
            [8.0, 0.0, 0.0],
            [9.0, 9.0, 9.0], // unused
        ],
        &[[0, 1, 2], [3, 4, 5], [6, 7, 8], [9, 10, 11], [0, 0, 1]],
    );
    let report = simforge_native::quality::mesh_quality(&input, &limits())
        .expect("valid disconnected mesh should produce a quality report");
    assert_eq!(report.degenerate_triangles, 2);
    assert_eq!(report.connected_components, 3);
    assert_eq!(report.isolated_vertices, 1);
    assert_eq!(report.unique_edges, 9);
    assert_eq!(report.surface_area, Some(1.5));
    assert_eq!(report.signed_volume, None);
}

#[test]
fn scaled_metrics_survive_large_translation_and_unrepresentable_ranges_are_null() {
    let translated = mesh(
        &[
            [1.0e16, 1.0e16, 1.0e16],
            [1.0e16 + 2.0, 1.0e16, 1.0e16],
            [1.0e16, 1.0e16 + 2.0, 1.0e16],
            [1.0e16, 1.0e16, 1.0e16 + 2.0],
        ],
        &[[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]],
    );
    let report = simforge_native::quality::mesh_quality(&translated, &limits())
        .expect("translated tetrahedron should produce a quality report");
    assert!(
        (report
            .surface_area
            .expect("translated tetrahedron should have finite surface area")
            - 9.464_101_615_137_755)
            .abs()
            < 1e-12,
        "translated tetrahedron surface area was {:?}",
        report.surface_area
    );
    assert!(
        (report
            .signed_volume
            .expect("translated tetrahedron should have signed volume")
            - 4.0 / 3.0)
            .abs()
            < 1e-12,
        "translated tetrahedron signed volume was {:?}",
        report.signed_volume
    );

    let tiny = mesh(
        &[[0.0, 0.0, 0.0], [1.0e-200, 0.0, 0.0], [0.0, 1.0e-200, 0.0]],
        &[[0, 1, 2]],
    );
    let report = simforge_native::quality::mesh_quality(&tiny, &limits())
        .expect("valid tiny triangle should produce a quality report");
    assert_eq!(report.surface_area, None);

    let huge = mesh(
        &[[0.0, 0.0, 0.0], [1.0e200, 0.0, 0.0], [0.0, 1.0e200, 0.0]],
        &[[0, 1, 2]],
    );
    let report = simforge_native::quality::mesh_quality(&huge, &limits())
        .expect("valid huge triangle should produce a quality report");
    assert_eq!(report.surface_area, None);
}

#[test]
fn exponent_carrying_geometry_preserves_mixed_scales_and_overflowed_differences() {
    let mixed_area = mesh(
        &[[0.0, 0.0, 0.0], [1.0e200, 0.0, 0.0], [0.0, 1.0e-200, 0.0]],
        &[[0, 1, 2]],
    );
    let report = simforge_native::quality::mesh_quality(&mixed_area, &limits())
        .expect("valid mixed-scale triangle should produce a quality report");
    assert_eq!(report.degenerate_triangles, 0);
    assert_eq!(report.surface_area, Some(0.5));

    let translated_mixed_area = mesh(
        &[
            [1.0e200, 0.0, 0.0],
            [1.0e200, 1.0e200, 0.0],
            [1.0e200, 0.0, 1.0e-200],
        ],
        &[[0, 1, 2]],
    );
    let report = simforge_native::quality::mesh_quality(&translated_mixed_area, &limits())
        .expect("translated mixed-scale triangle should produce a quality report");
    assert_eq!(report.degenerate_triangles, 0);
    assert_eq!(report.surface_area, Some(0.5));

    let overflowed_difference = mesh(
        &[
            [-1.0e308, 0.0, 0.0],
            [1.0e308, 0.0, 0.0],
            [-1.0e308, 1.0e-200, 0.0],
            [-1.0e308, 0.0, 1.0e-200],
        ],
        &[[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]],
    );
    let report = simforge_native::quality::mesh_quality(&overflowed_difference, &limits())
        .expect("closed mesh with overflowed coordinate differences should produce a report");
    assert_eq!(report.degenerate_triangles, 0);
    assert_eq!(report.boundary_edges, 0);
    assert_eq!(report.inconsistent_winding_edges, 0);
    let volume = report
        .signed_volume
        .expect("closed overflowed-difference mesh should have signed volume");
    let expected = (1.0 / 3.0) * 1.0e-92;
    assert!(
        (volume / expected - 1.0).abs() < 1e-14,
        "overflowed-difference volume {volume:.17e}; expected {expected:.17e}"
    );
}

#[test]
fn distinct_collinear_faces_are_degenerate_and_duplicate_faces_remain_index_topology() {
    let collinear = mesh(
        &[[0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [2.0, 2.0, 2.0]],
        &[[0, 1, 2]],
    );
    let report = simforge_native::quality::mesh_quality(&collinear, &limits())
        .expect("valid collinear face should produce a quality report");
    assert_eq!(report.degenerate_triangles, 1);
    assert_eq!(report.unique_edges, 0);
    assert_eq!(report.connected_components, 0);

    let duplicate = mesh(
        &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        &[[0, 1, 2], [0, 1, 2]],
    );
    let report = simforge_native::quality::mesh_quality(&duplicate, &limits())
        .expect("valid duplicate faces should produce a quality report");
    assert_eq!(report.unique_edges, 3);
    assert_eq!(report.boundary_edges, 0);
    assert_eq!(report.nonmanifold_edges, 0);
    assert_eq!(report.inconsistent_winding_edges, 3);
    assert_eq!(report.connected_components, 1);
}

#[test]
fn product_residual_preserves_nearly_cancelling_cross_products_and_volume() {
    let d = 2.0_f64.powi(-52);
    // The z cross product is 1*(1+2d) - (1+d)^2 = -d^2.
    let face = mesh(
        &[
            [0.0, 0.0, 0.0],
            [1.0, 1.0 + d, 0.0],
            [1.0 + d, 1.0 + 2.0 * d, 0.0],
        ],
        &[[0, 1, 2]],
    );
    let report = simforge_native::quality::mesh_quality(&face, &limits())
        .expect("valid near-cancelling face should produce a quality report");
    assert_eq!(report.degenerate_triangles, 0);
    assert_eq!(
        report.surface_area,
        Some(2.0_f64.powi(-105)),
        "near-cancelling face should retain its representable area"
    );

    let tetrahedron = mesh(
        &[
            [0.0, 0.0, 0.0],
            [1.0, 1.0 + d, 0.0],
            [1.0 + d, 1.0 + 2.0 * d, 0.0],
            [0.0, 0.0, 1.0],
        ],
        &[[0, 1, 2], [0, 3, 1], [1, 3, 2], [2, 3, 0]],
    );
    let report = simforge_native::quality::mesh_quality(&tetrahedron, &limits())
        .expect("closed near-cancelling tetrahedron should produce a quality report");
    assert_eq!(report.degenerate_triangles, 0);
    assert_eq!(report.boundary_edges, 0);
    assert_eq!(report.inconsistent_winding_edges, 0);
    // The supplied closed winding reverses the face normal, giving +d^2/6.
    let expected = 2.0_f64.powi(-104) / 6.0;
    let actual = report
        .signed_volume
        .expect("closed near-cancelling tetrahedron should have signed volume");
    assert!(
        (actual / expected - 1.0).abs() < 1e-14,
        "near-cancelling tetrahedron volume {actual:.17e}; expected {expected:.17e}"
    );

    let translated = mesh(
        &[
            [0.25, 0.5, 0.125],
            [1.25, 1.5 + d, 0.125],
            [1.25 + d, 1.5 + 2.0 * d, 0.125],
            [0.25, 0.5, 1.125],
        ],
        &[[0, 1, 2], [0, 3, 1], [1, 3, 2], [2, 3, 0]],
    );
    let report = simforge_native::quality::mesh_quality(&translated, &limits())
        .expect("translated near-cancelling tetrahedron should produce a quality report");
    assert_eq!(report.degenerate_triangles, 0);
    let actual = report
        .signed_volume
        .expect("translated closed tetrahedron should have signed volume");
    assert!(
        (actual / expected - 1.0).abs() < 1e-14,
        "translated tetra volume {actual:.17e}; expected {expected:.17e}; ratio {:.17e}",
        actual / expected
    );
}

#[test]
fn widely_separated_difference_exponents_preserve_area_and_closed_volume() {
    let h = 1.0e308;
    let e = 1.0e-300;
    let triangle = mesh(&[[e, 0.0, 0.0], [h, h, 0.0], [-h, -h, 0.0]], &[[0, 1, 2]]);
    let report = simforge_native::quality::mesh_quality(&triangle, &limits())
        .expect("wide-exponent triangle should produce a quality report");
    assert_eq!(report.degenerate_triangles, 0);
    assert!(
        (report
            .surface_area
            .expect("wide-exponent triangle should have finite surface area")
            / (h * e)
            - 1.0)
            .abs()
            < 1e-14,
        "wide-exponent triangle area was {:?}; expected {}",
        report.surface_area,
        h * e
    );

    let tetrahedron = mesh(
        &[[e, 0.0, 0.0], [h, h, 0.0], [-h, -h, 0.0], [e, 0.0, 1.0]],
        &[[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]],
    );
    let report = simforge_native::quality::mesh_quality(&tetrahedron, &limits())
        .expect("wide-exponent tetrahedron should produce a quality report");
    assert_eq!(report.degenerate_triangles, 0);
    assert_eq!(report.boundary_edges, 0);
    assert_eq!(report.inconsistent_winding_edges, 0);
    let expected = h * e / 3.0;
    assert!(
        (report
            .signed_volume
            .expect("wide-exponent closed tetrahedron should have signed volume")
            / expected
            - 1.0)
            .abs()
            < 1e-14,
        "wide-exponent tetrahedron volume was {:?}; expected {expected}",
        report.signed_volume
    );
}

#[test]
fn validation_limits_and_cancellation_are_preserved() {
    let valid = tetrahedron();
    let mut small = limits();
    small.max_vertices = 3;
    assert!(simforge_native::quality::mesh_quality(&valid, &small).is_err());

    let malformed = mesh(&[[0.0; 3]; 3], &[[0, 1, 3]]);
    assert!(simforge_native::quality::mesh_quality(&malformed, &limits()).is_err());

    let cancelled = CancellationToken::new();
    cancelled.cancel();
    assert!(matches!(
        simforge_native::quality::mesh_quality_cancellable(&valid, &limits(), &cancelled),
        Err(simforge_core::Error::Cancelled)
    ));
}

#[test]
fn edge_and_face_work_remain_bounded_by_generation_limits() {
    let input = mesh(
        &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        &[[0, 1, 2], [0, 1, 2]],
    );
    let mut small = limits();
    small.max_triangles = 1;
    assert!(simforge_native::quality::mesh_quality(&input, &small).is_err());
}

/// Closed, jittered two-sided grid ("pillow") with dyadic coordinates, so every
/// metric is reproducible bit for bit on any IEEE 754 platform.
fn pillow(cells: u32) -> Mesh {
    let mut state = 0x2545_f491_u32;
    let mut jitter = move || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(state >> 22) / 4096.0 + 1.0 / 64.0
    };
    let side = cells + 1;
    let border = |i: u32, j: u32| i == 0 || j == 0 || i == cells || j == cells;
    let mut positions = Vec::new();
    let mut top = vec![0_u32; (side * side) as usize];
    let mut bottom = top.clone();
    for j in 0..side {
        for i in 0..side {
            let index = (j * side + i) as usize;
            let (x, y) = (f64::from(i) / 8.0, f64::from(j) / 8.0);
            top[index] = u32::try_from(positions.len()).expect("small mesh");
            if border(i, j) {
                positions.push([x, y, 0.0]);
                bottom[index] = top[index];
            } else {
                positions.push([x, y, jitter()]);
                bottom[index] = u32::try_from(positions.len()).expect("small mesh");
                positions.push([x, y, -jitter()]);
            }
        }
    }
    let mut triangles = Vec::new();
    for j in 0..cells {
        for i in 0..cells {
            let corner = |di: u32, dj: u32| ((j + dj) * side + i + di) as usize;
            let (a, b, c, d) = (corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1));
            // Alternating diagonals keep every triangle off the flat seam (even `cells`).
            let quad = if (i + j) % 2 == 0 {
                [[a, b, c], [a, c, d]]
            } else {
                [[a, b, d], [b, c, d]]
            };
            for [p, q, r] in quad {
                triangles.push([top[p], top[q], top[r]]);
                triangles.push([bottom[p], bottom[r], bottom[q]]);
            }
        }
    }
    Mesh::new(positions, triangles)
}

#[test]
fn jittered_pillow_metrics_are_exact() {
    let closed =
        simforge_native::quality::mesh_quality(&pillow(24), &limits()).expect("valid closed mesh");
    let summary = |report: &simforge_native::quality::MeshQuality| {
        (
            report.vertices,
            report.triangles,
            report.unique_edges,
            report.boundary_edges,
            report.nonmanifold_edges,
            report.inconsistent_winding_edges,
            report.connected_components,
            report.isolated_vertices,
            report.degenerate_triangles,
            report.surface_area.map(f64::to_bits),
            report.signed_volume.map(f64::to_bits),
        )
    };
    assert_eq!(
        summary(&closed),
        (
            1154,
            2304,
            3456,
            0,
            0,
            0,
            1,
            0,
            0,
            Some(4_628_379_630_008_026_913),
            Some(4_612_231_490_727_226_026)
        ),
        "closed pillow"
    );

    let mut flipped = pillow(24);
    for triangle in flipped.triangles.iter_mut().step_by(7) {
        triangle.swap(1, 2);
    }
    let flipped =
        simforge_native::quality::mesh_quality(&flipped, &limits()).expect("valid flipped mesh");
    assert_eq!(
        summary(&flipped),
        (
            1154,
            2304,
            3456,
            0,
            0,
            990,
            1,
            0,
            0,
            Some(4_628_379_630_008_026_913),
            None
        ),
        "pillow with every seventh face flipped"
    );
}
