//! Pinned-runtime checks for primitive parity, Geometry Nodes, imports, and imported-file
//! confinement to allowed directories (ignored elsewhere).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use simforge_blender::BlenderGenerator;
use simforge_core::{
    AssetRecipe, CancellationToken, Error, GenerationLimits, GenerationOutput, GenerationRequest,
    Generator, GeometrySource, Material, Mesh, OutputFormat, Seed, Transform,
};
use simforge_graph::{Graph, Operation};

#[test]
#[ignore = "requires the pinned Blender 5.3.0 and CPython 3.13 runtime"]
fn live_generation_rejects_gltf_image_escaping_its_import_directory() {
    let generator = BlenderGenerator::try_new().expect("initialize Blender runtime");
    let dir = tempfile::tempdir().expect("temporary fixture directory");
    let import_dir = dir.path().join("asset");
    fs::create_dir(&import_dir).expect("create import directory");
    let texture = dir.path().join("outside.png");
    fs::write(&texture, b"outside image").expect("write external image");
    let scene = import_dir.join("scene.gltf");
    fs::write(
        &scene,
        br#"{"asset":{"version":"2.0"},"images":[{"uri":"../outside.png"}]}"#,
    )
    .expect("write escaping glTF");
    let mut recipe = AssetRecipe::cube("escaping-import", [1.0; 3]);
    recipe.generator = "blender".into();
    recipe.objects[0].geometry = GeometrySource::Import { path: scene };
    let output = tempfile::tempdir().expect("temporary output directory");
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let request = GenerationRequest::new(
        &recipe,
        output.path(),
        &[OutputFormat::Glb],
        Seed(0),
        &limits,
        &cancellation,
    );
    // Follow the engine's discovery-before-generation order. Direct backend
    // generate calls alone do not perform input-closure discovery.
    let error = generator
        .input_files(&recipe)
        .and_then(|_| generator.generate(&request))
        .expect_err("reject escaping image");
    assert!(
        matches!(error, Error::Unsupported(ref message)
            if message.contains("outside.png") && message.contains("outside allowed import directories")),
        "the escaping image is rejected as unsupported and names the outside image"
    );
    assert_eq!(
        fs::read_dir(output.path()).expect("read output").count(),
        0,
        "a rejected import writes no output files"
    );
}

#[test]
#[ignore = "requires the pinned Blender 5.3.0 and CPython 3.13 runtime"]
fn live_blender_integration_contract() {
    let generator = BlenderGenerator::try_new().expect("initialize Blender runtime");
    live_geometry_nodes_evaluate_and_export_real_geometry(&generator);
    live_cylinder_and_cone_match_portable_contract(&generator);
    live_grid_and_join_match_portable_contract(&generator);
    live_raw_mesh_takes_its_recipe_material(&generator);
    live_noise_is_repeatable_seeded_and_preserves_sphere_topology(&generator);
    live_import_recipe_transform_applies_to_whole_asset(&generator);
    live_mesh_import_preserves_vertex_normals_and_uvs(&generator);
    live_import_preserves_hierarchical_object_transforms(&generator);
}

#[allow(clippy::too_many_lines)]
fn live_cylinder_and_cone_match_portable_contract(generator: &BlenderGenerator) {
    use blr::BlenderSession;
    use blr::pyo3::prelude::*;

    fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }
    fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    for (name, operation, expected_vertices, expected_triangles, expected_bounds) in [
        (
            "gn-cylinder",
            Operation::Cylinder {
                radius: 1.5,
                depth: 4.0,
                segments: 8,
            },
            18,
            32,
            ([-1.5, -1.5, -2.0], [1.5, 1.5, 2.0]),
        ),
        (
            "gn-cone",
            Operation::Cone {
                radius: 1.5,
                depth: 4.0,
                segments: 8,
            },
            10,
            16,
            ([0.5, -1.5, -1.0], [3.5, 1.5, 3.0]),
        ),
    ] {
        let mut recipe = AssetRecipe::cube(name, [1.0; 3]);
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
        let mut graph = Graph::new(
            BTreeMap::from([("primitive".into(), operation)]),
            "primitive",
        );
        if name == "gn-cone" {
            graph.nodes.insert(
                "graph-transform".into(),
                Operation::Transform {
                    input: "primitive".into(),
                    translation: [0.0, 0.0, 1.0],
                    rotation_xyz: [0.0; 3],
                    scale: [1.0; 3],
                },
            );
            graph.output = "graph-transform".into();
            recipe.objects[0].transform.translation = [2.0, 0.0, 0.0];
        }
        recipe.objects[0].geometry = GeometrySource::Graph { graph };

        let output = tempfile::tempdir().expect("temporary primitive output directory");
        let formats = [OutputFormat::Glb];
        let limits = GenerationLimits::default();
        let cancellation = CancellationToken::new();
        let request = GenerationRequest::new(
            &recipe,
            output.path(),
            &formats,
            Seed(31),
            &limits,
            &cancellation,
        );
        let generated = generator
            .generate(&request)
            .expect("generate primitive GLB");
        assert_eq!(generated.metrics.objects, 1, "{name} object count");
        assert_eq!(
            generated.metrics.vertices, expected_vertices,
            "{name} vertex count"
        );
        assert_eq!(
            generated.metrics.triangles, expected_triangles,
            "{name} triangle count"
        );
        let bounds = generated.metrics.bounds.expect("primitive bounds");
        for (actual, expected) in bounds.min.into_iter().zip(expected_bounds.0) {
            assert!(
                (actual - expected).abs() < 1.0e-5,
                "{name} min bound: {bounds:?}"
            );
        }
        for (actual, expected) in bounds.max.into_iter().zip(expected_bounds.1) {
            assert!(
                (actual - expected).abs() < 1.0e-5,
                "{name} max bound: {bounds:?}"
            );
        }

        let (positions, triangles) = Python::attach(BlenderSession::from_attached)
            .expect("attach Blender for evaluated topology inspection")
            .run(|access| {
                let py = access.raw_python();
                let bpy = py.import("bpy")?;
                let context = bpy.getattr("context")?;
                let depsgraph = context.call_method0("evaluated_depsgraph_get")?;
                let object = bpy
                    .getattr("data")?
                    .getattr("objects")?
                    .get_item(name)?
                    .call_method1("evaluated_get", (&depsgraph,))?;
                let mesh = object.call_method0("to_mesh")?;
                mesh.call_method0("calc_loop_triangles")?;
                let positions = mesh
                    .getattr("vertices")?
                    .try_iter()?
                    .map(|vertex| {
                        vertex?
                            .getattr("co")?
                            .extract::<[f32; 3]>()
                            .map(|p| p.map(f64::from))
                    })
                    .collect::<PyResult<Vec<_>>>()?;
                let triangles = mesh
                    .getattr("loop_triangles")?
                    .try_iter()?
                    .map(|triangle| triangle?.getattr("vertices")?.extract::<[u32; 3]>())
                    .collect::<PyResult<Vec<_>>>()?;
                object.call_method1("to_mesh_clear", ())?;
                Ok((positions, triangles))
            })
            .expect("read evaluated Blender primitive topology");
        assert_eq!(
            positions.len(),
            expected_vertices,
            "{name} evaluated vertex count"
        );
        assert_eq!(
            triangles.len(),
            expected_triangles,
            "{name} evaluated triangle count"
        );
        let mut edge_directions = BTreeMap::<(u32, u32), (usize, i32)>::new();
        let mut signed_volume = 0.0;
        for [a, b, c] in triangles {
            let p = [
                positions[a as usize],
                positions[b as usize],
                positions[c as usize],
            ];
            signed_volume += dot(p[0], cross(p[1], p[2])) / 6.0;
            for (from, to) in [(a, b), (b, c), (c, a)] {
                let edge = (from.min(to), from.max(to));
                let entry = edge_directions.entry(edge).or_default();
                entry.0 += 1;
                entry.1 += if from < to { 1 } else { -1 };
            }
        }
        assert!(
            edge_directions
                .values()
                .all(|(uses, direction)| *uses == 2 && *direction == 0),
            "{name} must have consistently wound closed edges: {edge_directions:?}"
        );
        assert!(
            signed_volume > 0.0,
            "{name} primitive winding must point outward; signed volume={signed_volume}"
        );

        let glb = fs::read(output.path().join(format!("{name}.glb"))).expect("read primitive GLB");
        assert_eq!(
            &glb[..4],
            b"glTF",
            "{name} GLB starts with the glTF magic bytes"
        );
        let json_length =
            u32::from_le_bytes(glb[12..16].try_into().expect("GLB JSON length")) as usize;
        let document: serde_json::Value =
            serde_json::from_slice(&glb[20..20 + json_length]).expect("parse primitive GLB JSON");
        let pbr = &document["materials"][0]["pbrMetallicRoughness"];
        let color = pbr["baseColorFactor"]
            .as_array()
            .expect("base color factor");
        for (component, (actual, expected)) in color.iter().zip([0.2, 0.4, 0.6, 0.8]).enumerate() {
            let actual = actual.as_f64().expect("base color component");
            assert!(
                (actual - expected).abs() < 1e-6,
                "{name} PBR base-color component {component}: actual={actual}, expected={expected}"
            );
        }
        let metallic = pbr["metallicFactor"].as_f64().expect("metallic factor");
        assert!(
            (metallic - 0.35).abs() < 1e-6,
            "{name} PBR metallic: actual={metallic}, expected=0.35"
        );
        let roughness = pbr["roughnessFactor"].as_f64().expect("roughness factor");
        assert!(
            (roughness - 0.65).abs() < 1e-6,
            "{name} PBR roughness: actual={roughness}, expected=0.65"
        );
    }

    let mut large = AssetRecipe::cube("gn-cylinder-513", [1.0; 3]);
    large.generator = "blender".into();
    large.objects[0].geometry = GeometrySource::Graph {
        graph: Graph::new(
            BTreeMap::from([(
                "primitive".into(),
                Operation::Cylinder {
                    radius: 1.0,
                    depth: 2.0,
                    segments: 513,
                },
            )]),
            "primitive",
        ),
    };
    let output = tempfile::tempdir().expect("temporary high-segment output directory");
    let no_formats = [];
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let request = GenerationRequest::new(
        &large,
        output.path(),
        &no_formats,
        Seed(31),
        &limits,
        &cancellation,
    );
    let generated = generator
        .generate(&request)
        .expect("generate 513-segment cylinder without export");
    assert_eq!(
        generated.metrics.vertices,
        2 * 513 + 2,
        "a 513-segment capped cylinder has 2 * 513 + 2 vertices"
    );
    assert_eq!(
        generated.metrics.triangles,
        4 * 513,
        "a 513-segment capped cylinder has 4 * 513 triangles"
    );

    let mut invalid = large.clone();
    if let GeometrySource::Graph { graph } = &mut invalid.objects[0].geometry {
        graph.nodes.insert(
            "primitive".into(),
            Operation::Cylinder {
                radius: 0.0,
                depth: 2.0,
                segments: 8,
            },
        );
    }
    let invalid_request = GenerationRequest::new(
        &invalid,
        output.path(),
        &no_formats,
        Seed(31),
        &limits,
        &cancellation,
    );
    assert!(
        generator.generate(&invalid_request).is_err(),
        "a zero-radius cylinder is rejected"
    );

    for (as_cone, radius, depth) in [
        (false, f64::MAX, 1.0),
        (false, 1.0, f64::MAX),
        (false, f64::from_bits(1), 1.0),
        (false, 1.0, f64::from_bits(1)),
        (true, f64::MAX, 1.0),
        (true, 1.0, f64::MAX),
        (true, f64::from_bits(1), 1.0),
        (true, 1.0, f64::from_bits(1)),
        (true, 1.0, f64::from(f32::from_bits(1))),
    ] {
        let mut recipe = AssetRecipe::cube("unrepresentable-primitive", [1.0; 3]);
        recipe.generator = "blender".into();
        let operation = if as_cone {
            Operation::Cone {
                radius,
                depth,
                segments: 8,
            }
        } else {
            Operation::Cylinder {
                radius,
                depth,
                segments: 8,
            }
        };
        recipe.objects[0].geometry = GeometrySource::Graph {
            graph: Graph::new(
                BTreeMap::from([("primitive".into(), operation)]),
                "primitive",
            ),
        };
        let request = GenerationRequest::new(
            &recipe,
            output.path(),
            &no_formats,
            Seed(31),
            &limits,
            &cancellation,
        );
        assert!(
            generator.generate(&request).is_err(),
            "unrepresentable primitive is rejected: as_cone={as_cone}, radius={radius:?}, depth={depth:?}"
        );
    }

    let mut limited = limits.clone();
    limited.max_vertices = 8;
    let limit_request = GenerationRequest::new(
        &large,
        output.path(),
        &no_formats,
        Seed(31),
        &limited,
        &cancellation,
    );
    assert!(
        generator.generate(&limit_request).is_err(),
        "generation exceeding the vertex limit is rejected"
    );

    let cancelled = CancellationToken::new();
    cancelled.cancel();
    let cancelled_request = GenerationRequest::new(
        &large,
        output.path(),
        &no_formats,
        Seed(31),
        &limits,
        &cancelled,
    );
    assert!(
        generator.generate(&cancelled_request).is_err(),
        "generation with a cancelled token is rejected"
    );
}

#[allow(clippy::too_many_lines)] // One live scenario: evaluation, export and the exported glTF's checks.
fn live_geometry_nodes_evaluate_and_export_real_geometry(generator: &BlenderGenerator) {
    let descriptor = generator.descriptor();
    assert_eq!(
        descriptor.id, "blender",
        "the generator descriptor id is blender"
    );
    assert!(
        descriptor.version.starts_with("5.3.0+blr-0.2.0"),
        "the generator version is Blender 5.3.0 with blr 0.2.0, got {:?}",
        descriptor.version
    );

    let mut recipe = AssetRecipe::cube("gn-cube", [2.0; 3]);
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

    let output = tempfile::tempdir().expect("temporary output directory");
    let formats = [OutputFormat::Glb];
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let request = GenerationRequest::new(
        &recipe,
        output.path(),
        &formats,
        Seed(17),
        &limits,
        &cancellation,
    );
    let generated = generator
        .generate(&request)
        .expect("generate graph and GLB");
    assert_eq!(generated.metrics.objects, 1, "the recipe has one object");
    assert_eq!(generated.metrics.vertices, 8, "a cube has 8 vertices");
    assert_eq!(generated.metrics.triangles, 12, "a cube has 12 triangles");
    let bounds = generated.metrics.bounds.expect("evaluated bounds");
    assert_eq!(
        bounds.min, [-1.0; 3],
        "a cube of size 2 has minimum bound -1 on every axis"
    );
    assert_eq!(
        bounds.max, [1.0; 3],
        "a cube of size 2 has maximum bound 1 on every axis"
    );
    assert!(
        generated.metadata.contains_key("blender_version"),
        "generation metadata records the Blender version"
    );
    assert!(
        generated.metadata.contains_key("blr_version"),
        "generation metadata records the blr version"
    );
    let glb = output.path().join("gn-cube.glb");
    let bytes = fs::read(glb).expect("read exported GLB");
    assert!(
        bytes.len() > 20,
        "the exported GLB is longer than its header and JSON chunk header"
    );
    assert_eq!(
        &bytes[..4],
        b"glTF",
        "the exported GLB starts with the glTF magic bytes"
    );
    assert_eq!(
        u32::from_le_bytes(
            bytes[4..8]
                .try_into()
                .expect("GLB version field has four bytes")
        ),
        2,
        "the exported GLB is glTF container version 2"
    );
    assert_eq!(
        u32::from_le_bytes(
            bytes[8..12]
                .try_into()
                .expect("GLB length field has four bytes")
        ) as usize,
        bytes.len(),
        "the GLB length field matches the exported file size"
    );
    let json_length = u32::from_le_bytes(
        bytes[12..16]
            .try_into()
            .expect("GLB JSON length field has four bytes"),
    ) as usize;
    assert_eq!(
        &bytes[16..20],
        b"JSON",
        "the first GLB chunk is the JSON chunk"
    );
    let document: serde_json::Value =
        serde_json::from_slice(&bytes[20..20 + json_length]).expect("parse GLB JSON");
    let pbr = &document["materials"][0]["pbrMetallicRoughness"];
    let color = pbr["baseColorFactor"].as_array().expect("PBR base color");
    for (actual, expected) in color.iter().zip([0.2, 0.4, 0.6, 0.8]) {
        assert!(
            (actual.as_f64().expect("PBR color component is numeric") - expected).abs() < 1.0e-6,
            "the PBR base-color component {actual:?} matches the expected {expected}"
        );
    }
    assert!(
        (pbr["metallicFactor"]
            .as_f64()
            .expect("PBR metallic factor is numeric")
            - 0.35)
            .abs()
            < 1.0e-6,
        "the PBR metallic factor is 0.35"
    );
    assert!(
        (pbr["roughnessFactor"]
            .as_f64()
            .expect("PBR roughness factor is numeric")
            - 0.65)
            .abs()
            < 1.0e-6,
        "the PBR roughness factor is 0.65"
    );
}

fn live_noise_is_repeatable_seeded_and_preserves_sphere_topology(generator: &BlenderGenerator) {
    let mut recipe = AssetRecipe::cube("seeded-noise", [2.0; 3]);
    recipe.generator = "blender".into();
    recipe.objects[0].geometry = GeometrySource::Graph {
        graph: Graph::new(
            BTreeMap::from([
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
            "noise",
        ),
    };

    let generate = |seed| {
        let output = tempfile::tempdir().expect("temporary output directory");
        let formats = [OutputFormat::Glb];
        let limits = GenerationLimits::default();
        let cancellation = CancellationToken::new();
        let request = GenerationRequest::new(
            &recipe,
            output.path(),
            &formats,
            Seed(seed),
            &limits,
            &cancellation,
        );
        let generated = generator.generate(&request).expect("generate seeded noise");
        let bytes = fs::read(output.path().join("seeded-noise.glb")).expect("read generated GLB");
        (generated.metrics, bytes)
    };

    let (first_metrics, first_bytes) = generate(71);
    let (repeat_metrics, repeat_bytes) = generate(71);
    let (other_metrics, other_bytes) = generate(72);

    assert_eq!(
        first_metrics.vertices,
        16 * (8 - 1) + 2,
        "noise displacement preserves the UV sphere vertex count"
    );
    assert_eq!(
        first_metrics.triangles,
        2 * 16 * (8 - 1),
        "noise displacement preserves the UV sphere triangle count"
    );
    assert_eq!(
        first_metrics.bounds, repeat_metrics.bounds,
        "the same seed yields the same bounds"
    );
    assert_eq!(
        first_bytes, repeat_bytes,
        "the same seed yields byte-identical GLB output"
    );
    assert_ne!(
        first_metrics.bounds, other_metrics.bounds,
        "a different seed yields different bounds"
    );
    assert_ne!(
        first_bytes, other_bytes,
        "a different seed yields different GLB output"
    );
}

fn live_import_recipe_transform_applies_to_whole_asset(generator: &BlenderGenerator) {
    let mut source = AssetRecipe::cube("source-cube", [2.0; 3]);
    source.generator = "blender".into();
    let source_dir = tempfile::tempdir().expect("temporary source directory");
    let source_output = generate_glb(generator, &source, source_dir.path(), Seed(5));
    assert_eq!(
        source_output
            .metrics
            .bounds
            .expect("source cube bounds")
            .min,
        [-1.0; 3],
        "the source cube has minimum bound -1 on every axis"
    );

    let mut imported = AssetRecipe::cube("placed-cube", [2.0; 3]);
    imported.generator = "blender".into();
    imported.objects[0].geometry = GeometrySource::Import {
        path: source_dir.path().join("source-cube.glb"),
    };
    imported.objects[0].transform = Transform {
        translation: [3.0, 0.0, 0.0],
        rotation_xyz: [0.0; 3],
        scale: [2.0, 1.0, 1.0],
    };
    let imported_dir = tempfile::tempdir().expect("temporary imported directory");
    let output = generate_glb(generator, &imported, imported_dir.path(), Seed(5));
    let bounds = output.metrics.bounds.expect("imported geometry bounds");
    assert_eq!(
        bounds.min,
        [1.0, -1.0, -1.0],
        "the import transform scales x by 2 and translates by 3 for the minimum bound"
    );
    assert_eq!(
        bounds.max,
        [5.0, 1.0, 1.0],
        "the import transform scales x by 2 and translates by 3 for the maximum bound"
    );
}

fn live_mesh_import_preserves_vertex_normals_and_uvs(generator: &BlenderGenerator) {
    use blr::BlenderSession;
    use blr::pyo3::prelude::*;

    let mut recipe = AssetRecipe::cube("attribute-mesh", [1.0; 3]);
    recipe.generator = "blender".into();
    recipe.objects[0].geometry = GeometrySource::Mesh {
        mesh: {
            let mut mesh = Mesh::new(
                vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
                vec![[0, 1, 2]],
            );
            mesh.normals = vec![[0.0, 0.0, -1.0]; 3];
            mesh.uvs = vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
            mesh
        },
    };
    let output_dir = tempfile::tempdir().expect("temporary output directory");
    let formats = [OutputFormat::Glb];
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let request = GenerationRequest::new(
        &recipe,
        output_dir.path(),
        &formats,
        Seed(4),
        &limits,
        &cancellation,
    );
    generator
        .generate(&request)
        .expect("generate mesh with attributes");

    Python::attach(BlenderSession::from_attached)
        .expect("attach Blender for attribute inspection")
        .run(|access| {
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
                assert_eq!(
                    actual, expected,
                    "the imported mesh keeps the UV coordinates at index {index}"
                );
            }
            let normals = data.getattr("corner_normals")?;
            for (corner, normal) in normals.try_iter()?.enumerate() {
                let actual: [f32; 3] = normal?.getattr("vector")?.extract()?;
                for (axis, (actual, expected)) in
                    actual.into_iter().zip([0.0, 0.0, -1.0]).enumerate()
                {
                    assert!(
                        (actual - expected).abs() < 1.0e-4,
                        "corner normal {corner}, axis {axis}: actual={actual}, expected={expected}"
                    );
                }
            }
            Ok(())
        })
        .expect("inspect preserved Blender mesh attributes");

    let bytes = fs::read(output_dir.path().join("attribute-mesh.glb"))
        .expect("read exported attributed GLB");
    let json_length = u32::from_le_bytes(
        bytes[12..16]
            .try_into()
            .expect("GLB JSON length field has four bytes"),
    ) as usize;
    let document: serde_json::Value =
        serde_json::from_slice(&bytes[20..20 + json_length]).expect("parse GLB JSON");
    let attributes = &document["meshes"][0]["primitives"][0]["attributes"];
    assert!(
        attributes.get("TEXCOORD_0").is_some(),
        "the exported GLB primitive has a TEXCOORD_0 attribute"
    );
    assert!(
        attributes.get("NORMAL").is_some(),
        "the exported GLB primitive has a NORMAL attribute"
    );
}

#[allow(clippy::too_many_lines)] // One live scenario: authoring the hierarchy, importing it and checking every placement.
fn live_import_preserves_hierarchical_object_transforms(generator: &BlenderGenerator) {
    use blr::BlenderSession;
    use blr::pyo3::prelude::*;
    use blr::pyo3::types::PyDict;

    let mut source = AssetRecipe::cube("hierarchy-root", [1.0; 3]);
    source.generator = "blender".into();
    source.objects[0].geometry = GeometrySource::Mesh {
        mesh: Mesh::new(
            vec![
                [-0.5, -0.5, -0.5],
                [0.5, -0.5, -0.5],
                [0.5, 0.5, -0.5],
                [-0.5, 0.5, -0.5],
                [-0.5, -0.5, 0.5],
                [0.5, -0.5, 0.5],
                [0.5, 0.5, 0.5],
                [-0.5, 0.5, 0.5],
            ],
            vec![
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
        ),
    };
    let mut child = source.objects[0].clone();
    child.name = "hierarchy-child".into();
    source.objects.push(child);

    let source_dir = tempfile::tempdir().expect("temporary source directory");
    let formats = [];
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let request = GenerationRequest::new(
        &source,
        source_dir.path(),
        &formats,
        Seed(8),
        &limits,
        &cancellation,
    );
    generator
        .generate(&request)
        .expect("generate hierarchy source objects");
    let glb_path = source_dir.path().join("hierarchy.glb");
    Python::attach(BlenderSession::from_attached)
        .expect("attach Blender to create hierarchical GLB")
        .run(|access| {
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
    assert!(
        glb_path.is_file(),
        "the hierarchical GLB artifact exists at {}",
        glb_path.display()
    );

    let mut imported = AssetRecipe::cube("placed-hierarchy", [1.0; 3]);
    imported.generator = "blender".into();
    imported.objects[0].geometry = GeometrySource::Import { path: glb_path };
    imported.objects[0].transform = Transform {
        translation: [3.0, 0.0, 0.0],
        rotation_xyz: [0.0; 3],
        scale: [1.0; 3],
    };
    let imported_dir = tempfile::tempdir().expect("temporary imported directory");
    let output = generate_glb(generator, &imported, imported_dir.path(), Seed(8));
    assert_eq!(
        output.metrics.objects, 1,
        "the hierarchical import is merged into one object"
    );
    let bounds = output.metrics.bounds.expect("hierarchical import bounds");
    assert_eq!(
        bounds.min,
        [3.5, -0.5, -0.5],
        "the imported hierarchy keeps parent and child offsets in the minimum bound"
    );
    assert_eq!(
        bounds.max,
        [4.5, 2.5, 0.5],
        "the imported hierarchy keeps parent and child offsets in the maximum bound"
    );
}

/// A grid counts cells, lies in the XY plane and is centred; a join keeps every input.
fn live_grid_and_join_match_portable_contract(generator: &BlenderGenerator) {
    let grid = Operation::Grid {
        size: [2.0, 4.0],
        subdivisions: [2, 3],
    };
    let joined = BTreeMap::from([
        ("grid".to_owned(), grid.clone()),
        ("cube".to_owned(), Operation::Cube { size: [1.0; 3] }),
        (
            "raised".to_owned(),
            Operation::Transform {
                input: "cube".into(),
                translation: [0.0, 0.0, 2.0],
                rotation_xyz: [0.0; 3],
                scale: [1.0; 3],
            },
        ),
        (
            "both".to_owned(),
            Operation::Join {
                inputs: vec!["grid".into(), "raised".into()],
            },
        ),
    ]);
    // A repeated input joins one copy per reference, as the portable evaluator does.
    let repeated = BTreeMap::from([
        ("cube".to_owned(), Operation::Cube { size: [1.0; 3] }),
        (
            "thrice".to_owned(),
            Operation::Join {
                inputs: vec!["cube".into(), "cube".into(), "cube".into()],
            },
        ),
    ]);
    for (name, graph, vertices, triangles, expected_bounds) in [
        (
            "gn-grid",
            Graph::new(BTreeMap::from([("grid".to_owned(), grid)]), "grid"),
            12,
            12,
            ([-1.0, -2.0, 0.0], [1.0, 2.0, 0.0]),
        ),
        (
            "gn-join-repeated",
            Graph::new(repeated, "thrice"),
            24,
            36,
            ([-0.5; 3], [0.5; 3]),
        ),
        (
            "gn-join",
            Graph::new(joined, "both"),
            20,
            24,
            ([-1.0, -2.0, 0.0], [1.0, 2.0, 2.5]),
        ),
    ] {
        let mut recipe = AssetRecipe::cube(name, [1.0; 3]);
        recipe.generator = "blender".into();
        recipe.objects[0].geometry = GeometrySource::Graph { graph };
        let output = tempfile::tempdir().expect("temporary grid output directory");
        let generated = generate_glb(generator, &recipe, output.path(), Seed(5));
        assert_eq!(generated.metrics.objects, 1, "{name} object count");
        assert_eq!(generated.metrics.vertices, vertices, "{name} vertex count");
        assert_eq!(
            generated.metrics.triangles, triangles,
            "{name} triangle count"
        );
        let bounds = generated.metrics.bounds.expect("grid bounds");
        for (actual, expected) in bounds
            .min
            .into_iter()
            .chain(bounds.max)
            .zip(expected_bounds.0.into_iter().chain(expected_bounds.1))
        {
            assert!(
                (actual - expected).abs() < 1.0e-5,
                "{name} bounds: {bounds:?}"
            );
        }
    }
}

fn live_raw_mesh_takes_its_recipe_material(generator: &BlenderGenerator) {
    let mut recipe = AssetRecipe::cube("mesh-material", [1.0; 3]);
    recipe.generator = "blender".into();
    recipe.objects[0].geometry = GeometrySource::Mesh {
        mesh: Mesh::new(
            vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            vec![[0, 1, 2]],
        ),
    };
    recipe.materials.insert(
        "pbr".into(),
        Material {
            base_color: [0.2, 0.4, 0.6, 1.0],
            metallic: 0.35,
            roughness: 0.65,
        },
    );
    recipe.objects[0].material = Some("pbr".into());
    let output = tempfile::tempdir().expect("temporary mesh output directory");
    let generated = generate_glb(generator, &recipe, output.path(), Seed(0));
    assert_eq!(
        generated.metrics.triangles, 1,
        "the raw triangle is exported"
    );
    let glb = fs::read(output.path().join("mesh-material.glb")).expect("read mesh GLB");
    let json_length = u32::from_le_bytes(glb[12..16].try_into().expect("GLB JSON length")) as usize;
    let document: serde_json::Value =
        serde_json::from_slice(&glb[20..20 + json_length]).expect("parse mesh GLB JSON");
    let materials = document["materials"].as_array().expect("GLB materials");
    assert_eq!(materials.len(), 1, "one recipe material: {materials:?}");
    assert_eq!(
        materials[0]["name"], "SimForgeMaterial_mesh-material",
        "the material is named after its object"
    );
    let pbr = &materials[0]["pbrMetallicRoughness"];
    let expected = [0.2, 0.4, 0.6, 1.0];
    for (channel, expected) in expected.into_iter().enumerate() {
        let actual = pbr["baseColorFactor"][channel]
            .as_f64()
            .expect("base color channel");
        assert!(
            (actual - expected).abs() < 1.0e-4,
            "base color channel {channel}: {pbr}"
        );
    }
    for (field, expected) in [("metallicFactor", 0.35), ("roughnessFactor", 0.65)] {
        let actual = pbr[field].as_f64().expect("PBR factor");
        assert!((actual - expected).abs() < 1.0e-4, "{field}: {pbr}");
    }
    assert_eq!(
        document["meshes"][0]["primitives"][0]["material"], 0,
        "the triangle is bound to the material"
    );
}

fn generate_glb(
    generator: &BlenderGenerator,
    recipe: &AssetRecipe,
    output_dir: &Path,
    seed: Seed,
) -> GenerationOutput {
    let formats = [OutputFormat::Glb];
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let request =
        GenerationRequest::new(recipe, output_dir, &formats, seed, &limits, &cancellation);
    generator.generate(&request).expect("generate GLB")
}
