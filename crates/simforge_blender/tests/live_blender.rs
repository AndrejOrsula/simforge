use simforge_blender::BlenderGenerator;
use simforge_core::{
    CancellationToken, GenerationLimits, GenerationRequest, Generator, GeometrySource, Material,
    OutputFormat, Seed,
};
use simforge_graph::Operation;

#[test]
#[ignore = "requires the pinned Blender 5.2.2 and CPython 3.13 runtime"]
fn live_blender_integration_contract() {
    let generator = BlenderGenerator::new().expect("initialize Blender runtime");
    live_geometry_nodes_evaluate_and_export_real_geometry(&generator);
    live_noise_is_repeatable_seeded_and_preserves_sphere_topology(&generator);
    live_import_recipe_transform_applies_to_whole_asset(&generator);
    live_mesh_import_preserves_vertex_normals_and_uvs(&generator);
    live_import_preserves_hierarchical_object_transforms(&generator);
}

fn live_geometry_nodes_evaluate_and_export_real_geometry(generator: &BlenderGenerator) {
    let descriptor = generator.descriptor();
    assert_eq!(descriptor.id, "blender");
    assert!(descriptor.version.starts_with("5.2.2+blr-0.2.0"));

    let mut recipe = simforge_core::AssetRecipe::cube("gn-cube", [2.0; 3]);
    recipe.generator = "blender".into();
    recipe.materials.insert(
        "pbr".into(),
        Material {
            base_color: [0.2, 0.4, 0.6, 0.8],
            metallic: 0.35,
            roughness: 0.65,
        },
    );
    recipe.objects[0].material = Some("pbr".into());
    let GeometrySource::Graph { graph } = &mut recipe.objects[0].geometry else {
        panic!("cube helper must create a graph");
    };
    graph.nodes.insert(
        "cube".into(),
        Operation::Cube {
            size: [2.0, 2.0, 2.0],
        },
    );
    graph.output = "cube".into();

    let output = tempfile::tempdir().expect("temporary output directory");
    let formats = [OutputFormat::Glb];
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let request = GenerationRequest {
        recipe: &recipe,
        output_dir: output.path(),
        formats: &formats,
        seed: Seed(17),
        limits: &limits,
        cancellation: &cancellation,
    };
    let generated = generator
        .generate(&request)
        .expect("generate graph and GLB");
    assert_eq!(generated.metrics.objects, 1);
    assert_eq!(generated.metrics.vertices, 8);
    assert_eq!(generated.metrics.triangles, 12);
    let bounds = generated.metrics.bounds.expect("evaluated bounds");
    assert_eq!(bounds.min, [-1.0; 3]);
    assert_eq!(bounds.max, [1.0; 3]);
    assert!(generated.metadata.contains_key("blender_version"));
    assert!(generated.metadata.contains_key("blr_version"));
    let glb = output.path().join("gn-cube.glb");
    let bytes = std::fs::read(glb).expect("read exported GLB");
    assert!(bytes.len() > 20);
    assert_eq!(&bytes[..4], b"glTF");
    assert_eq!(
        u32::from_le_bytes(
            bytes[4..8]
                .try_into()
                .expect("GLB version field has four bytes")
        ),
        2
    );
    assert_eq!(
        u32::from_le_bytes(
            bytes[8..12]
                .try_into()
                .expect("GLB length field has four bytes")
        ) as usize,
        bytes.len()
    );
    let json_length = u32::from_le_bytes(
        bytes[12..16]
            .try_into()
            .expect("GLB JSON length field has four bytes"),
    ) as usize;
    assert_eq!(&bytes[16..20], b"JSON");
    let document: serde_json::Value =
        serde_json::from_slice(&bytes[20..20 + json_length]).expect("parse GLB JSON");
    let pbr = &document["materials"][0]["pbrMetallicRoughness"];
    let color = pbr["baseColorFactor"].as_array().expect("PBR base color");
    for (actual, expected) in color.iter().zip([0.2, 0.4, 0.6, 0.8]) {
        assert!(
            (actual.as_f64().expect("PBR color component is numeric") - expected).abs() < 1.0e-6
        );
    }
    assert!(
        (pbr["metallicFactor"]
            .as_f64()
            .expect("PBR metallic factor is numeric")
            - 0.35)
            .abs()
            < 1.0e-6
    );
    assert!(
        (pbr["roughnessFactor"]
            .as_f64()
            .expect("PBR roughness factor is numeric")
            - 0.65)
            .abs()
            < 1.0e-6
    );
}

fn live_noise_is_repeatable_seeded_and_preserves_sphere_topology(generator: &BlenderGenerator) {
    let mut recipe = simforge_core::AssetRecipe::cube("seeded-noise", [2.0; 3]);
    recipe.generator = "blender".into();
    recipe.objects[0].geometry = GeometrySource::Graph {
        graph: simforge_graph::Graph {
            schema_version: 1,
            nodes: std::collections::BTreeMap::from([
                (
                    "sphere".into(),
                    Operation::UvSphere {
                        radius: 1.0,
                        segments: 16,
                        rings: 8,
                    },
                ),
                (
                    "noise".into(),
                    Operation::NoiseDisplace {
                        input: "sphere".into(),
                        amplitude: 0.2,
                        frequency: 1.7,
                        seed: 23,
                    },
                ),
            ]),
            output: "noise".into(),
        },
    };

    let generate = |seed| {
        let output = tempfile::tempdir().expect("temporary output directory");
        let formats = [OutputFormat::Glb];
        let limits = GenerationLimits::default();
        let cancellation = CancellationToken::new();
        let request = GenerationRequest {
            recipe: &recipe,
            output_dir: output.path(),
            formats: &formats,
            seed: Seed(seed),
            limits: &limits,
            cancellation: &cancellation,
        };
        let generated = generator.generate(&request).expect("generate seeded noise");
        let bytes =
            std::fs::read(output.path().join("seeded-noise.glb")).expect("read generated GLB");
        (generated.metrics, bytes)
    };

    let (first_metrics, first_bytes) = generate(71);
    let (repeat_metrics, repeat_bytes) = generate(71);
    let (other_metrics, other_bytes) = generate(72);

    assert_eq!(first_metrics.vertices, 16 * (8 - 1) + 2);
    assert_eq!(first_metrics.triangles, 2 * 16 * (8 - 1));
    assert_eq!(first_metrics.bounds, repeat_metrics.bounds);
    assert_eq!(first_bytes, repeat_bytes);
    assert_ne!(first_metrics.bounds, other_metrics.bounds);
    assert_ne!(first_bytes, other_bytes);
}

fn live_import_recipe_transform_applies_to_whole_asset(generator: &BlenderGenerator) {
    let mut source = simforge_core::AssetRecipe::cube("source-cube", [2.0; 3]);
    source.generator = "blender".into();
    let source_dir = tempfile::tempdir().expect("temporary source directory");
    let source_output = generate_glb(generator, &source, source_dir.path(), Seed(5));
    assert_eq!(
        source_output
            .metrics
            .bounds
            .expect("source cube bounds")
            .min,
        [-1.0; 3]
    );

    let mut imported = simforge_core::AssetRecipe::cube("placed-cube", [2.0; 3]);
    imported.generator = "blender".into();
    imported.objects[0].geometry = GeometrySource::Import {
        path: source_dir.path().join("source-cube.glb"),
    };
    imported.objects[0].transform = simforge_core::Transform {
        translation: [3.0, 0.0, 0.0],
        rotation_xyz: [0.0; 3],
        scale: [2.0, 1.0, 1.0],
    };
    let imported_dir = tempfile::tempdir().expect("temporary imported directory");
    let output = generate_glb(generator, &imported, imported_dir.path(), Seed(5));
    let bounds = output.metrics.bounds.expect("imported geometry bounds");
    assert_eq!(bounds.min, [1.0, -1.0, -1.0]);
    assert_eq!(bounds.max, [5.0, 1.0, 1.0]);
}

fn live_mesh_import_preserves_vertex_normals_and_uvs(generator: &BlenderGenerator) {
    use blr::{BlenderSession, pyo3::prelude::*};

    let mut recipe = simforge_core::AssetRecipe::cube("attribute-mesh", [1.0; 3]);
    recipe.generator = "blender".into();
    recipe.objects[0].geometry = GeometrySource::Mesh {
        mesh: simforge_core::Mesh {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            triangles: vec![[0, 1, 2]],
            normals: vec![[0.0, 0.0, -1.0]; 3],
            uvs: vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
        },
    };
    let output_dir = tempfile::tempdir().expect("temporary output directory");
    let formats = [OutputFormat::Glb];
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let request = GenerationRequest {
        recipe: &recipe,
        output_dir: output_dir.path(),
        formats: &formats,
        seed: Seed(4),
        limits: &limits,
        cancellation: &cancellation,
    };
    generator
        .generate(&request)
        .expect("generate mesh with attributes");

    Python::attach(BlenderSession::from_attached)
        .expect("attach Blender for attribute inspection")
        .with_python(|access| {
            let py = access.raw_python();
            let bpy = py.import("bpy")?;
            let object = bpy
                .getattr("data")?
                .getattr("objects")?
                .get_item("attribute-mesh")?;
            let data = object.getattr("data")?;
            let uv_layer = data.getattr("uv_layers")?.get_item("UVMap")?;
            let uv_data = uv_layer.getattr("data")?;
            let expected_uvs = [[0.0_f32, 0.0], [1.0, 0.0], [0.0, 1.0]];
            for (index, expected) in expected_uvs.into_iter().enumerate() {
                let actual: [f32; 2] = uv_data.get_item(index)?.getattr("uv")?.extract()?;
                assert_eq!(actual, expected);
            }
            let normals = data.getattr("corner_normals")?;
            for normal in normals.try_iter()? {
                let actual: [f32; 3] = normal?.getattr("vector")?.extract()?;
                for (actual, expected) in actual.into_iter().zip([0.0, 0.0, -1.0]) {
                    assert!((actual - expected).abs() < 1.0e-4);
                }
            }
            Ok(())
        })
        .expect("inspect preserved Blender mesh attributes");

    let bytes = std::fs::read(output_dir.path().join("attribute-mesh.glb"))
        .expect("read exported attributed GLB");
    let json_length = u32::from_le_bytes(
        bytes[12..16]
            .try_into()
            .expect("GLB JSON length field has four bytes"),
    ) as usize;
    let document: serde_json::Value =
        serde_json::from_slice(&bytes[20..20 + json_length]).expect("parse GLB JSON");
    let attributes = &document["meshes"][0]["primitives"][0]["attributes"];
    assert!(attributes.get("TEXCOORD_0").is_some());
    assert!(attributes.get("NORMAL").is_some());
}

fn live_import_preserves_hierarchical_object_transforms(generator: &BlenderGenerator) {
    use blr::{
        BlenderSession,
        pyo3::{prelude::*, types::PyDict},
    };

    let mut source = simforge_core::AssetRecipe::cube("hierarchy-root", [1.0; 3]);
    source.generator = "blender".into();
    source.objects[0].geometry = GeometrySource::Mesh {
        mesh: simforge_core::Mesh {
            positions: vec![
                [-0.5, -0.5, -0.5],
                [0.5, -0.5, -0.5],
                [0.5, 0.5, -0.5],
                [-0.5, 0.5, -0.5],
                [-0.5, -0.5, 0.5],
                [0.5, -0.5, 0.5],
                [0.5, 0.5, 0.5],
                [-0.5, 0.5, 0.5],
            ],
            triangles: vec![
                [0, 2, 1],
                [0, 3, 2],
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
            ],
            normals: Vec::new(),
            uvs: Vec::new(),
        },
    };
    let mut child = source.objects[0].clone();
    child.name = "hierarchy-child".into();
    source.objects.push(child);

    let source_dir = tempfile::tempdir().expect("temporary source directory");
    let formats = [];
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let request = GenerationRequest {
        recipe: &source,
        output_dir: source_dir.path(),
        formats: &formats,
        seed: Seed(8),
        limits: &limits,
        cancellation: &cancellation,
    };
    generator
        .generate(&request)
        .expect("generate hierarchy source objects");
    let glb_path = source_dir.path().join("hierarchy.glb");
    Python::attach(BlenderSession::from_attached)
        .expect("attach Blender to create hierarchical GLB")
        .with_python(|access| {
            let py = access.raw_python();
            let bpy = py.import("bpy")?;
            let objects = bpy.getattr("data")?.getattr("objects")?;
            let root = objects.get_item("hierarchy-root")?;
            let child = objects.get_item("hierarchy-child")?;
            root.setattr("location", [1.0, 0.0, 0.0])?;
            child.setattr("parent", &root)?;
            child.setattr("location", [0.0, 2.0, 0.0])?;
            let kwargs = PyDict::new(py);
            kwargs.set_item("filepath", glb_path.to_string_lossy().as_ref())?;
            kwargs.set_item("export_format", "GLB")?;
            bpy.getattr("ops")?
                .getattr("export_scene")?
                .getattr("gltf")?
                .call((), Some(&kwargs))?;
            Ok(())
        })
        .expect("export hierarchical Blender scene");
    assert!(glb_path.is_file());

    let mut imported = simforge_core::AssetRecipe::cube("placed-hierarchy", [1.0; 3]);
    imported.generator = "blender".into();
    imported.objects[0].geometry = GeometrySource::Import { path: glb_path };
    imported.objects[0].transform = simforge_core::Transform {
        translation: [3.0, 0.0, 0.0],
        rotation_xyz: [0.0; 3],
        scale: [1.0; 3],
    };
    let imported_dir = tempfile::tempdir().expect("temporary imported directory");
    let output = generate_glb(generator, &imported, imported_dir.path(), Seed(8));
    assert_eq!(output.metrics.objects, 1);
    let bounds = output.metrics.bounds.expect("hierarchical import bounds");
    assert_eq!(bounds.min, [3.5, -0.5, -0.5]);
    assert_eq!(bounds.max, [4.5, 2.5, 0.5]);
}

fn generate_glb(
    generator: &BlenderGenerator,
    recipe: &simforge_core::AssetRecipe,
    output_dir: &std::path::Path,
    seed: Seed,
) -> simforge_core::GenerationOutput {
    let formats = [OutputFormat::Glb];
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let request = GenerationRequest {
        recipe,
        output_dir,
        formats: &formats,
        seed,
        limits: &limits,
        cancellation: &cancellation,
    };
    generator.generate(&request).expect("generate GLB")
}
