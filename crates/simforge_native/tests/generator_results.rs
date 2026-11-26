//! Public generator regression cases for native geometry and request contracts.

use std::fs;

use simforge_core::{
    AssetRecipe, CancellationToken, Error, ExecutionModel, GenerationLimits, GenerationRequest,
    Generator, GeometrySource, Mesh, OutputFormat, Seed, Transform,
};
use simforge_native::NativeGenerator;
use tempfile::TempDir;

fn recipe_with_mesh(
    positions: Vec<[f64; 3]>,
    triangles: Vec<[u32; 3]>,
    normals: Vec<[f64; 3]>,
    transform: Transform,
) -> AssetRecipe {
    let mut recipe = AssetRecipe::cube("mesh", [1.0; 3]);
    let mut mesh = Mesh::new(positions, triangles);
    mesh.normals = normals;
    recipe.objects[0].geometry = GeometrySource::Mesh { mesh };
    recipe.objects[0].transform = transform;
    recipe
}

fn generate_obj(recipe: &AssetRecipe, limits: &GenerationLimits) -> (TempDir, String) {
    let directory = tempfile::tempdir().expect("generator test should create output directory");
    let formats = [OutputFormat::Obj];
    let cancellation = CancellationToken::new();
    let request = GenerationRequest::new(
        recipe,
        directory.path(),
        &formats,
        Seed(0),
        limits,
        &cancellation,
    );
    let output = NativeGenerator
        .generate(&request)
        .expect("native generator should export the mesh fixture");
    assert_eq!(
        output.artifacts.len(),
        2,
        "OBJ generation should report both its geometry and material files"
    );
    let text = fs::read_to_string(directory.path().join("mesh.obj"))
        .expect("native OBJ artifact should be readable");
    (directory, text)
}

fn records(text: &str, prefix: &str) -> Vec<[f64; 3]> {
    text.lines()
        .filter_map(|line| {
            let rest = line.strip_prefix(prefix)?;
            let values: Vec<f64> = rest
                .split_whitespace()
                .map(|value| value.parse().expect("OBJ coordinate should be numeric"))
                .collect();
            Some([values[0], values[1], values[2]])
        })
        .collect()
}

fn assert_vec_close(actual: [f64; 3], expected: [f64; 3], context: &str) {
    for axis in 0..3 {
        assert!(
            (actual[axis] - expected[axis]).abs() < 1.0e-12,
            "{context}: axis {axis} was {}, expected {}",
            actual[axis],
            expected[axis]
        );
    }
}

#[test]
fn native_descriptor_matches_advertised_contract() {
    let descriptor = NativeGenerator.descriptor();
    assert_eq!(
        descriptor.id, "native",
        "native descriptor ID should be stable"
    );
    assert_eq!(
        descriptor.version,
        env!("CARGO_PKG_VERSION"),
        "native descriptor version should track the package version"
    );
    assert_eq!(
        descriptor.formats,
        vec![
            OutputFormat::Obj,
            OutputFormat::Stl,
            OutputFormat::Ply,
            OutputFormat::Glb,
            OutputFormat::Gltf,
            OutputFormat::Sdf,
        ],
        "native descriptor should advertise exactly its documented formats"
    );
    assert_eq!(
        descriptor.execution,
        ExecutionModel::InProcess,
        "native generator should declare in-process execution"
    );
}

#[test]
fn recipe_names_outside_the_file_alphabet_still_export() {
    for (name, file) in [
        ("unit cube", "unit_cube.stl"),
        ("a/b", "a_b.stl"),
        ("..", "__.stl"),
        ("β.v2", "_.v2.stl"),
    ] {
        let recipe = AssetRecipe::cube(name, [1.0; 3]);
        let directory = tempfile::tempdir().expect("generator test should create output directory");
        let formats = [OutputFormat::Stl];
        let limits = GenerationLimits::default();
        let cancellation = CancellationToken::new();
        let request = GenerationRequest::new(
            &recipe,
            directory.path(),
            &formats,
            Seed(0),
            &limits,
            &cancellation,
        );
        NativeGenerator
            .generate(&request)
            .expect("every valid recipe name should export");
        assert!(
            directory.path().join(file).is_file(),
            "recipe {name:?} should export {file}"
        );
    }
}

#[test]
fn generation_applies_xyz_rotation_scale_translation_and_reflection_winding() {
    let transform = Transform {
        translation: [5.0, -6.0, 7.0],
        rotation_xyz: [0.3, 0.5, 0.7],
        scale: [-2.0, 3.0, 4.0],
    };
    let recipe = recipe_with_mesh(
        vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        vec![[0, 1, 2]],
        Vec::new(),
        transform,
    );
    let (_directory, text) = generate_obj(&recipe, &GenerationLimits::default());
    let positions = records(&text, "v ");
    assert_eq!(
        positions.len(),
        3,
        "all transformed source vertices should export"
    );
    assert_vec_close(
        positions[0],
        [
            3.657_575_667_682_084,
            -7.130_708_416_762_287,
            7.958_851_077_208_406,
        ],
        "first transformed basis vertex",
    );
    assert_vec_close(
        positions[1],
        [
            3.478_754_381_736_661_3,
            -3.534_136_891_487_617_7,
            7.778_030_140_156_693,
        ],
        "second transformed basis vertex",
    );
    assert_vec_close(
        positions[2],
        [
            7.162_747_150_543_653_5,
            -5.723_865_727_768_461,
            10.353_546_574_376_814,
        ],
        "third transformed basis vertex",
    );
    assert!(
        text.lines().any(|line| line == "f 1//1 3//3 2//2"),
        "a transform with negative determinant should reverse triangle winding"
    );
}

#[test]
fn supplied_normals_use_inverse_scale_and_are_normalized() {
    let recipe = recipe_with_mesh(
        vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        vec![[0, 1, 2]],
        vec![[1.0, 2.0, 3.0]; 3],
        Transform {
            scale: [-2.0, 3.0, 4.0],
            ..Transform::default()
        },
    );
    let (_directory, text) = generate_obj(&recipe, &GenerationLimits::default());
    let normals = records(&text, "vn ");
    assert_eq!(normals.len(), 3, "each supplied normal should be exported");
    for normal in normals {
        assert_vec_close(
            normal,
            [
                -0.445_976_487_748_299_8,
                0.594_635_316_997_733,
                0.668_964_731_622_449_6,
            ],
            "inverse-scaled supplied normal",
        );
    }
}

#[test]
fn generated_normals_are_area_weighted_at_shared_vertices() {
    let recipe = recipe_with_mesh(
        vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 3.0],
        ],
        vec![[0, 1, 2], [0, 2, 3]],
        Vec::new(),
        Transform::default(),
    );
    let (_directory, text) = generate_obj(&recipe, &GenerationLimits::default());
    let normals = records(&text, "vn ");
    assert_eq!(
        normals.len(),
        4,
        "missing normals should be generated per vertex"
    );
    assert_vec_close(
        normals[0],
        [0.948_683_298_050_513_8, 0.0, 0.316_227_766_016_837_94],
        "shared vertex should combine +X area three and +Z area one",
    );
    assert_vec_close(normals[1], [0.0, 0.0, 1.0], "first face normal");
    assert_vec_close(normals[3], [1.0, 0.0, 0.0], "second face normal");
}

#[test]
fn equal_area_faces_produce_their_normalized_mean() {
    let recipe = recipe_with_mesh(
        vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        ],
        vec![[0, 1, 2], [0, 3, 1]],
        Vec::new(),
        Transform::default(),
    );
    let (_directory, text) = generate_obj(&recipe, &GenerationLimits::default());
    let normals = records(&text, "vn ");
    assert_eq!(
        normals.len(),
        4,
        "two equal-area faces should generate vertex normals"
    );
    let component = 1.0 / 2.0_f64.sqrt();
    assert_vec_close(
        normals[0],
        [0.0, component, component],
        "shared vertex should average equal +Y and +Z face normals",
    );
}

#[test]
fn generated_normals_remain_valid_when_raw_cross_products_overflow() {
    let recipe = recipe_with_mesh(
        vec![[0.0, 0.0, 0.0], [1.0e200, 0.0, 0.0], [0.0, 1.0e200, 0.0]],
        vec![[0, 1, 2]],
        Vec::new(),
        Transform::default(),
    );
    let (_directory, text) = generate_obj(&recipe, &GenerationLimits::default());
    let normals = records(&text, "vn ");
    assert_eq!(
        normals.len(),
        3,
        "large finite triangle should retain generated normals"
    );
    for normal in normals {
        assert_vec_close(normal, [0.0, 0.0, 1.0], "scaled triangle normal");
    }
}

#[test]
fn generator_rejects_degenerate_mesh_without_publishing_obj() {
    let recipe = recipe_with_mesh(
        vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
        vec![[0, 1, 2]],
        Vec::new(),
        Transform::default(),
    );
    let directory =
        tempfile::tempdir().expect("degenerate mesh test should create output directory");
    let formats = [OutputFormat::Obj];
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let request = GenerationRequest::new(
        &recipe,
        directory.path(),
        &formats,
        Seed(0),
        &limits,
        &cancellation,
    );
    assert!(
        matches!(
            NativeGenerator.generate(&request),
            Err(Error::InvalidRecipe(_))
        ),
        "native generation should reject a zero-area triangle"
    );
    assert_eq!(
        fs::read_dir(directory.path())
            .expect("degenerate mesh output directory should remain readable")
            .count(),
        0,
        "failed geometry evaluation should not publish OBJ artifacts"
    );
}

#[test]
fn scaled_fallback_area_weights_faces_after_raw_cross_products_overflow() {
    let recipe = recipe_with_mesh(
        vec![
            [0.0, 0.0, 0.0],
            [0.0, 1.0e200, 0.0],
            [0.0, 1.0e200, 3.0e200],
            [1.0e200, 0.0, 0.0],
        ],
        vec![[0, 1, 2], [0, 3, 1]],
        Vec::new(),
        Transform::default(),
    );
    let (_directory, text) = generate_obj(&recipe, &GenerationLimits::default());
    let normals = records(&text, "vn ");
    assert_eq!(
        normals.len(),
        4,
        "overflowing faces should retain generated vertex normals"
    );
    assert_vec_close(
        normals[0],
        [0.948_683_298_050_513_8, 0.0, 0.316_227_766_016_837_94],
        "scaled fallback should weight a three-times-larger +X face over +Z",
    );
    assert_vec_close(
        normals[1],
        [0.948_683_298_050_513_8, 0.0, 0.316_227_766_016_837_94],
        "second shared vertex should receive the same area-weighted normal",
    );
    assert_vec_close(normals[2], [1.0, 0.0, 0.0], "first overflowing face normal");
    assert_vec_close(
        normals[3],
        [0.0, 0.0, 1.0],
        "second overflowing face normal",
    );
}

#[test]
fn scaled_normal_fallback_handles_oblique_edges_across_signed_extremes() {
    let recipe = recipe_with_mesh(
        vec![
            [-1.0e308, -1.0e308, 0.0],
            [1.0e308, 0.0, 0.0],
            [0.0, 1.0e308, 1.0e308],
        ],
        vec![[0, 1, 2]],
        Vec::new(),
        Transform::default(),
    );
    let (_directory, text) = generate_obj(&recipe, &GenerationLimits::default());
    let normals = records(&text, "vn ");
    assert_eq!(
        normals.len(),
        3,
        "overflowing oblique triangle should export generated normals"
    );
    let inverse_length = 1.0 / 14.0_f64.sqrt();
    for normal in normals {
        assert_vec_close(
            normal,
            [inverse_length, -2.0 * inverse_length, 3.0 * inverse_length],
            "scaled fallback should preserve cross-product direction across signed extremes",
        );
    }
}

#[test]
fn scaled_normal_fallback_handles_same_sign_nonzero_coordinate_differences() {
    let recipe = recipe_with_mesh(
        vec![
            [1.0e308, 1.0e308, 0.0],
            [5.0e307, 1.0e308, 0.0],
            [1.0e308, 5.0e307, 1.0e308],
        ],
        vec![[0, 1, 2]],
        Vec::new(),
        Transform::default(),
    );
    let (_directory, text) = generate_obj(&recipe, &GenerationLimits::default());
    let normals = records(&text, "vn ");
    assert_eq!(
        normals.len(),
        3,
        "finite same-sign extreme edges should yield normals"
    );
    for normal in &normals {
        for component in normal {
            if *component == 0.0 {
                assert!(
                    !component.is_sign_negative(),
                    "equal-coordinate edge components should export positive zero"
                );
            }
        }
    }
    let inverse_length = 1.0 / 5.0_f64.sqrt();
    for normal in normals {
        assert_vec_close(
            normal,
            [0.0, 2.0 * inverse_length, inverse_length],
            "same-sign fallback edges should retain their signed difference",
        );
    }
}

#[test]
fn equal_edge_components_preserve_positive_zero_in_exported_normals() {
    let recipe = recipe_with_mesh(
        vec![
            [-1.0e200, -1.0e200, -1.0e200],
            [-1.0e200, -1.0e200, 0.0],
            [-1.0e200, 0.0, -1.0e200],
        ],
        vec![[0, 1, 2]],
        Vec::new(),
        Transform::default(),
    );
    let (_directory, text) = generate_obj(&recipe, &GenerationLimits::default());
    let normals = records(&text, "vn ");
    assert_eq!(
        normals.len(),
        3,
        "overflowing triangle should export three normals"
    );
    for normal in normals {
        assert_vec_close(
            normal,
            [-1.0, 0.0, 0.0],
            "equal edge components should stay zero",
        );
        assert!(
            !normal[1].is_sign_negative() && !normal[2].is_sign_negative(),
            "equal-coordinate edge components should preserve positive zero in OBJ"
        );
    }
}

#[test]
fn mesh_limits_allow_exact_boundary_and_reject_one_over() {
    let recipe = recipe_with_mesh(
        vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        vec![[0, 1, 2]],
        Vec::new(),
        Transform::default(),
    );
    let exact = GenerationLimits {
        max_vertices: 3,
        max_triangles: 1,
        ..GenerationLimits::default()
    };
    let (_directory, text) = generate_obj(&recipe, &exact);
    assert_eq!(
        records(&text, "v ").len(),
        3,
        "exact geometry limits should be accepted"
    );

    let mut too_few_vertices = exact.clone();
    too_few_vertices.max_vertices = 2;
    let directory = tempfile::tempdir().expect("limit test should create output directory");
    let formats = [OutputFormat::Obj];
    let cancellation = CancellationToken::new();
    let request = GenerationRequest::new(
        &recipe,
        directory.path(),
        &formats,
        Seed(0),
        &too_few_vertices,
        &cancellation,
    );
    assert!(
        matches!(
            NativeGenerator.generate(&request),
            Err(Error::InvalidRecipe(_))
        ),
        "mesh with one vertex over the configured limit should fail"
    );

    let mut too_few_triangles = exact;
    too_few_triangles.max_triangles = 0;
    let directory =
        tempfile::tempdir().expect("triangle limit test should create output directory");
    let cancellation = CancellationToken::new();
    let request = GenerationRequest::new(
        &recipe,
        directory.path(),
        &formats,
        Seed(0),
        &too_few_triangles,
        &cancellation,
    );
    assert!(
        matches!(
            NativeGenerator.generate(&request),
            Err(Error::InvalidRecipe(_))
        ),
        "mesh with one triangle over the configured limit should fail"
    );
}

#[test]
fn scene_limits_count_vertices_and_triangles_across_objects() {
    let mut recipe = recipe_with_mesh(
        vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        vec![[0, 1, 2]],
        Vec::new(),
        Transform::default(),
    );
    let mut second = recipe.objects[0].clone();
    second.name = "second".into();
    recipe.objects.push(second);

    let exact = GenerationLimits {
        max_vertices: 6,
        max_triangles: 2,
        ..GenerationLimits::default()
    };
    let (_directory, text) = generate_obj(&recipe, &exact);
    assert_eq!(
        records(&text, "v ").len(),
        6,
        "scene totals at both geometry limits should be accepted"
    );

    let too_few_vertices = GenerationLimits {
        max_vertices: 5,
        max_triangles: 2,
        ..GenerationLimits::default()
    };
    let directory =
        tempfile::tempdir().expect("scene vertex limit test should create output directory");
    let formats = [OutputFormat::Obj];
    let cancellation = CancellationToken::new();
    let request = GenerationRequest::new(
        &recipe,
        directory.path(),
        &formats,
        Seed(0),
        &too_few_vertices,
        &cancellation,
    );
    assert!(
        matches!(
            NativeGenerator.generate(&request),
            Err(Error::InvalidRecipe(_))
        ),
        "scene vertex totals above the configured limit should fail"
    );

    let too_few_triangles = GenerationLimits {
        max_vertices: 6,
        max_triangles: 1,
        ..GenerationLimits::default()
    };
    let directory =
        tempfile::tempdir().expect("scene triangle limit test should create output directory");
    let cancellation = CancellationToken::new();
    let request = GenerationRequest::new(
        &recipe,
        directory.path(),
        &formats,
        Seed(0),
        &too_few_triangles,
        &cancellation,
    );
    assert!(
        matches!(
            NativeGenerator.generate(&request),
            Err(Error::InvalidRecipe(_))
        ),
        "scene triangle totals above the configured limit should fail"
    );
}

#[test]
fn generation_propagates_cancellation_and_rejects_other_backends() {
    let recipe = AssetRecipe::cube("mesh", [1.0; 3]);
    let directory = tempfile::tempdir().expect("cancellation test should create output directory");
    let formats = [OutputFormat::Obj];
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    cancellation.cancel();
    let request = GenerationRequest::new(
        &recipe,
        directory.path(),
        &formats,
        Seed(0),
        &limits,
        &cancellation,
    );
    assert!(
        matches!(NativeGenerator.generate(&request), Err(Error::Cancelled)),
        "pre-cancelled generation should return the cancellation error"
    );

    let mut non_native = recipe;
    non_native.generator = "blender".into();
    let cancellation = CancellationToken::new();
    let request = GenerationRequest::new(
        &non_native,
        directory.path(),
        &formats,
        Seed(0),
        &limits,
        &cancellation,
    );
    assert!(
        matches!(
            NativeGenerator.generate(&request),
            Err(Error::Unsupported(_))
        ),
        "native generator should reject a recipe assigned to another backend"
    );
}
