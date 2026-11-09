//! Core contracts through the public API: recipe validation and hashing, canonical output
//! format names, and rejection of invalid mesh, scene, transform and material values.

use std::error::Error as _;
use std::path::PathBuf;

use simforge_core::{
    AssetRecipe, CancellationToken, Error, ExecutionModel, GenerationLimits, GenerationOutput,
    GenerationRequest, Generator, GeneratorDescriptor, GeometrySource, Material, Mesh, MeshObject,
    OutputFormat, Result, Scene, Seed, Transform,
};

#[test]
fn cube_recipe_validates_and_hash_is_stable() {
    let recipe = AssetRecipe::cube("unit cube", [1.0; 3]);
    recipe
        .validate(&GenerationLimits::default())
        .expect("cube recipe is valid");
    assert_eq!(
        recipe.canonical_hash().expect("recipe serializes"),
        recipe.canonical_hash().expect("recipe serializes")
    );

    let mut changed = recipe.clone();
    changed.objects[0].name = "other cube".into();
    assert_ne!(
        recipe.canonical_hash().expect("recipe serializes"),
        changed.canonical_hash().expect("recipe serializes")
    );
}

#[test]
fn output_formats_have_canonical_names_and_preserve_serde_contract() {
    let expected = [
        "obj", "stl", "ply", "glb", "gltf", "sdf", "blend", "abc", "fbx", "usd", "usda", "usdc",
        "usdz",
    ];

    assert_eq!(OutputFormat::ALL.len(), expected.len());
    for (format, name) in OutputFormat::ALL.iter().copied().zip(expected) {
        assert_eq!(format.as_str(), name);
        assert_eq!(format.to_string(), name);
        assert_eq!(name.parse::<OutputFormat>(), Ok(format));
        assert_eq!(
            serde_json::to_string(&format).expect("format serializes"),
            format!("\"{name}\"")
        );
        assert_eq!(
            serde_json::from_str::<OutputFormat>(&format!("\"{name}\""))
                .expect("canonical format name deserializes"),
            format
        );
    }
}

#[test]
fn output_format_parser_rejects_noncanonical_names_with_owned_input() {
    for invalid in ["", "OBJ", " obj", "obj ", ".obj"] {
        let error = invalid
            .parse::<OutputFormat>()
            .expect_err("noncanonical spelling is rejected");
        assert_eq!(
            error.to_string(),
            format!("unknown output format {invalid:?}")
        );
        assert_eq!(
            error,
            invalid
                .parse::<OutputFormat>()
                .expect_err("noncanonical spelling is rejected")
        );
        assert!(error.source().is_none());
    }

    let input = String::from(" OBJ ");
    let error = input
        .parse::<OutputFormat>()
        .expect_err("noncanonical spelling is rejected");
    drop(input);
    assert_eq!(error.to_string(), "unknown output format \" OBJ \"");
}

#[test]
fn recipe_limits_and_extension_support_are_explicit() {
    let recipe = AssetRecipe::cube("cube", [1.0; 3]);
    let limits = GenerationLimits {
        max_objects: 0,
        ..GenerationLimits::default()
    };
    assert!(matches!(
        recipe.validate(&limits),
        Err(Error::InvalidRecipe(_))
    ));

    let mut two_cubes = AssetRecipe::cube("two cubes", [1.0; 3]);
    let mut second = two_cubes.objects[0].clone();
    second.name = "second".into();
    two_cubes.objects.push(second);
    let limits = GenerationLimits {
        max_vertices: 15,
        ..GenerationLimits::default()
    };
    assert!(matches!(
        two_cubes.validate(&limits),
        Err(Error::InvalidRecipe(_))
    ));

    let mut recipe = recipe;
    recipe.extensions.insert(
        "vendor:feature".into(),
        serde_json::json!({"enabled": true}),
    );
    recipe
        .validate(&GenerationLimits::default())
        .expect("namespaced extension is valid");
    assert!(matches!(
        recipe.validate_extensions(&[]),
        Err(Error::Unsupported(_))
    ));
    assert!(
        recipe
            .validate_extensions(&["vendor:feature".into()])
            .is_ok()
    );
}

#[test]
fn mesh_scene_transform_and_material_reject_invalid_values() {
    let mesh = Mesh::new(vec![[0.0, 0.0, 0.0]], vec![[0, 0, 1]]);
    assert!(matches!(mesh.validate(), Err(Error::InvalidRecipe(_))));
    assert!(matches!(
        Transform {
            scale: [1.0, 0.0, 1.0],
            ..Transform::default()
        }
        .validate(),
        Err(Error::InvalidRecipe(message)) if message.contains("scale components must be nonzero")
    ));
    assert!(matches!(
        Material {
            metallic: f64::NAN,
            ..Material::default()
        }
        .validate(),
        Err(Error::InvalidRecipe(message)) if message.contains("material values must be finite")
    ));

    let scene = Scene {
        objects: vec![MeshObject::new(
            "point",
            Mesh::new(vec![[2.0, -1.0, 3.0]], vec![]),
        )],
    };
    let stats = scene.validate().expect("point scene is valid");
    assert_eq!((stats.objects, stats.vertices, stats.triangles), (1, 1, 0));
    assert_eq!(
        stats.bounds.expect("point scene has bounds").min,
        [2.0, -1.0, 3.0]
    );
}

#[test]
fn seeds_are_repeatable_separated_and_checked() {
    let seed = Seed(42);
    assert_eq!(seed.derive("mesh", 1), seed.derive("mesh", 1));
    assert_ne!(seed.derive("mesh", 1), seed.derive("material", 1));
    let sample = seed.unit_f64("mesh", 3);
    assert!((0.0..1.0).contains(&sample));
    assert!(matches!(
        Seed(u64::MAX).checked_add(1),
        Err(Error::InvalidRecipe(_))
    ));
}

#[test]
fn serde_rejects_unknown_recipe_fields_and_cancellation_is_shared() {
    let json = r#"{"schema_version":1,"name":"cube","kind":"model","generator":"native","objects":[],"materials":{},"metadata":{},"extensions":{},"unexpected":true}"#;
    let error = serde_json::from_str::<AssetRecipe>(json).expect_err("unknown field is rejected");
    assert!(
        error.to_string().contains("unknown field `unexpected`"),
        "{error}"
    );
    let token = CancellationToken::new();
    let clone = token.clone();
    token.cancel();
    assert!(matches!(clone.check(), Err(Error::Cancelled)));
}

struct InputListingGenerator;

impl Generator for InputListingGenerator {
    fn descriptor(&self) -> GeneratorDescriptor {
        GeneratorDescriptor::new(
            "input-test",
            "1",
            vec![OutputFormat::Obj],
            ExecutionModel::InProcess,
        )
    }

    fn generate(&self, _request: &GenerationRequest<'_>) -> Result<GenerationOutput> {
        Err(Error::Backend("not used in input listing test".into()))
    }
}

struct CancellingInputListingGenerator {
    cancellation: CancellationToken,
}

impl Generator for CancellingInputListingGenerator {
    fn descriptor(&self) -> GeneratorDescriptor {
        InputListingGenerator.descriptor()
    }

    fn generate(&self, request: &GenerationRequest<'_>) -> Result<GenerationOutput> {
        InputListingGenerator.generate(request)
    }

    fn input_files(&self, _recipe: &AssetRecipe) -> Result<Vec<PathBuf>> {
        self.cancellation.cancel();
        Ok(Vec::new())
    }
}

#[test]
fn limits_defaults_and_default_generator_file_closure_are_explicit() {
    let limits = GenerationLimits::default();
    assert_eq!(limits.max_input_bytes, 1024 * 1024 * 1024);
    assert_eq!(limits.max_variants, 10_000);
    let legacy_limits: GenerationLimits = serde_json::from_str(
        r#"{"graph":{"max_nodes":8,"max_depth":4,"max_vertices":100,"max_triangles":200},"max_objects":3,"max_vertices":100,"max_triangles":200,"max_artifact_bytes":4096}"#,
    )
    .expect("legacy limits deserialize with defaults");
    assert_eq!(legacy_limits.max_input_bytes, limits.max_input_bytes);
    assert_eq!(legacy_limits.max_variants, limits.max_variants);

    let mut recipe = AssetRecipe::cube("imported", [1.0; 3]);
    recipe.objects[0].geometry = GeometrySource::Import {
        path: PathBuf::from("models/asset.obj"),
    };
    let listed = InputListingGenerator
        .input_files(&recipe)
        .expect("default input listing succeeds");
    assert_eq!(listed, [PathBuf::from("models/asset.obj")]);
}

#[test]
fn default_cancellable_input_listing_checks_before_and_after_compatibility_hook() {
    let recipe = AssetRecipe::cube("cube", [1.0; 3]);
    let before = CancellationToken::new();
    before.cancel();
    assert!(matches!(
        InputListingGenerator.input_files_cancellable(&recipe, &before),
        Err(Error::Cancelled)
    ));

    let during = CancellationToken::new();
    let generator = CancellingInputListingGenerator {
        cancellation: during.clone(),
    };
    assert!(matches!(
        generator.input_files_cancellable(&recipe, &during),
        Err(Error::Cancelled)
    ));
}
