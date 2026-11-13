//! Regression tests for recipe and scene validation boundaries.

use simforge_core::{
    AssetKind, AssetRecipe, Error, GenerationLimits, GeometrySource, Material, Mesh, MeshObject,
    ObjectSpec, Scene,
};

fn assert_invalid(error: &Error, reason: &str) {
    assert_eq!(
        error.to_string(),
        format!("invalid recipe: {reason}"),
        "validation returned an unexpected error message"
    );
}

fn mesh_recipe(mesh: Mesh) -> AssetRecipe {
    AssetRecipe::new(
        "mesh-recipe",
        AssetKind::Model,
        "native",
        vec![ObjectSpec::new("mesh", GeometrySource::Mesh { mesh })],
    )
}

#[test]
fn mesh_normals_and_uvs_must_be_empty_or_match_positions() {
    let positions = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let mut mesh = Mesh::new(positions.clone(), Vec::new());
    assert!(
        mesh.validate().is_ok(),
        "empty optional attributes are valid"
    );

    mesh.normals = vec![[0.0, 0.0, 1.0]; positions.len()];
    mesh.uvs = vec![[0.0, 0.0]; positions.len()];
    assert!(
        mesh.validate().is_ok(),
        "one attribute per position is valid"
    );

    mesh.normals.pop();
    assert_invalid(
        &mesh.validate().expect_err("short normals must be rejected"),
        "mesh normals must be empty or match positions",
    );

    mesh.normals = vec![[0.0, 0.0, 1.0]; positions.len()];
    mesh.uvs.pop();
    assert_invalid(
        &mesh.validate().expect_err("short UVs must be rejected"),
        "mesh UVs must be empty or match positions",
    );
}

#[test]
fn material_requires_finite_values_and_in_range_components() {
    let material = Material {
        metallic: f64::NAN,
        ..Material::default()
    };
    assert_invalid(
        &material
            .validate()
            .expect_err("NaN metallic must be rejected"),
        "material values must be finite",
    );

    let material = Material {
        base_color: [0.8, 0.8, -0.01, 1.0],
        ..Material::default()
    };
    assert_invalid(
        &material
            .validate()
            .expect_err("negative color must be rejected"),
        "material color, metallic, and roughness must be in [0, 1]",
    );

    let material = Material {
        metallic: 1.01,
        ..Material::default()
    };
    assert_invalid(
        &material
            .validate()
            .expect_err("metallic above one must be rejected"),
        "material color, metallic, and roughness must be in [0, 1]",
    );

    let material = Material {
        roughness: -0.01,
        ..Material::default()
    };
    assert_invalid(
        &material
            .validate()
            .expect_err("negative roughness must be rejected"),
        "material color, metallic, and roughness must be in [0, 1]",
    );

    let material = Material {
        base_color: [0.0, 1.0, 0.0, 1.0],
        metallic: 1.0,
        roughness: 0.0,
    };
    assert!(
        material.validate().is_ok(),
        "inclusive range endpoints are valid"
    );
}

#[test]
fn recipe_accepts_object_count_equal_to_limit() {
    let mut recipe = AssetRecipe::cube("single", [1.0; 3]);
    let limits = GenerationLimits {
        max_objects: 1,
        ..GenerationLimits::default()
    };
    assert!(
        recipe.validate(&limits).is_ok(),
        "count at the limit is valid"
    );

    recipe.objects.push(ObjectSpec::new(
        "second",
        GeometrySource::Import {
            path: "asset.glb".into(),
        },
    ));
    assert_invalid(
        &recipe
            .validate(&limits)
            .expect_err("count over the limit must be rejected"),
        "object count exceeds generation limit",
    );
}

#[test]
fn import_geometry_contributes_no_declared_mesh_counts() {
    let recipe = AssetRecipe::new(
        "import",
        AssetKind::Model,
        "native",
        vec![ObjectSpec::new(
            "imported",
            GeometrySource::Import {
                path: "asset.glb".into(),
            },
        )],
    );
    let limits = GenerationLimits {
        max_vertices: 0,
        max_triangles: 0,
        ..GenerationLimits::default()
    };
    assert!(
        recipe.validate(&limits).is_ok(),
        "imports do not declare mesh counts during recipe validation"
    );
}

#[test]
fn recipe_geometry_counts_may_equal_generation_limits() {
    let mesh = Mesh::new(
        vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        vec![[0, 1, 2]],
    );
    let recipe = mesh_recipe(mesh);
    let limits = GenerationLimits {
        max_vertices: 3,
        max_triangles: 1,
        ..GenerationLimits::default()
    };
    assert!(
        recipe.validate(&limits).is_ok(),
        "counts at both limits are valid"
    );

    let vertex_limits = GenerationLimits {
        max_vertices: 2,
        ..limits.clone()
    };
    assert_invalid(
        &recipe
            .validate(&vertex_limits)
            .expect_err("vertex count over the limit must be rejected"),
        "recipe vertex count exceeds generation limit",
    );

    let triangle_limits = GenerationLimits {
        max_triangles: 0,
        ..limits
    };
    assert_invalid(
        &recipe
            .validate(&triangle_limits)
            .expect_err("triangle count over the limit must be rejected"),
        "recipe triangle count exceeds generation limit",
    );
}

#[test]
fn recipe_accepts_a_declared_object_material() {
    let mut recipe = AssetRecipe::cube("material-recipe", [1.0; 3]);
    recipe.objects[0].material = Some("surface".into());
    recipe
        .materials
        .insert("surface".into(), Material::default());
    assert!(recipe.validate(&GenerationLimits::default()).is_ok());

    recipe.materials.clear();
    assert_invalid(
        &recipe
            .validate(&GenerationLimits::default())
            .expect_err("missing material references must be rejected"),
        "object \"material-recipe\" references missing material \"surface\"",
    );
}

#[test]
fn empty_scene_has_no_bounds_and_default_limits_are_exact() {
    let stats = Scene::default().validate().expect("empty scene is valid");
    assert_eq!(stats.objects, 0, "empty scenes contain no objects");
    assert_eq!(stats.vertices, 0, "empty scenes contain no positions");
    assert_eq!(stats.triangles, 0, "empty scenes contain no triangles");
    assert_eq!(stats.bounds, None, "empty scenes have no bounds");

    let limits = GenerationLimits::default();
    assert_eq!(
        limits.max_artifact_bytes, 4_294_967_296,
        "default artifact cap is 4 GiB"
    );
    assert_eq!(
        limits.max_input_bytes, 1_073_741_824,
        "default input cap is 1 GiB"
    );
    assert_eq!(limits.max_variants, 10_000, "default variant cap is 10,000");
}

#[test]
fn scene_stats_count_positions_and_compute_exact_bounds() {
    let first = MeshObject::new(
        "first",
        Mesh::new(vec![[-2.0, 1.0, 0.0], [1.0, 4.0, 2.0]], vec![[0, 1, 1]]),
    );
    let second = MeshObject::new("second", Mesh::new(vec![[3.0, -1.0, 5.0]], Vec::new()));
    let stats = Scene {
        objects: vec![first, second],
    }
    .validate()
    .expect("valid meshes produce scene metrics");
    assert_eq!(stats.objects, 2, "object count includes both meshes");
    assert_eq!(stats.vertices, 3, "vertex count includes every position");
    assert_eq!(
        stats.triangles, 1,
        "triangle count includes each triangle entry"
    );
    let bounds = stats.bounds.expect("positions produce bounds");
    assert_eq!(bounds.min, [-2.0, -1.0, 0.0], "bounds use axis minima");
    assert_eq!(bounds.max, [3.0, 4.0, 5.0], "bounds use axis maxima");
}

#[test]
fn recipe_names_are_nonempty_and_free_of_control_characters() {
    for name in ["", "   ", "line\nbreak", "tab\tbed"] {
        let error = AssetRecipe::cube(name, [1.0; 3])
            .validate(&GenerationLimits::default())
            .expect_err("blank and control-character names are rejected");
        assert_invalid(
            &error,
            "recipe name must be nonempty and contain no control characters",
        );
    }
}
