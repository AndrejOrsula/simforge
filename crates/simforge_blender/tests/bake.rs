//! `blender:bake` schema 2: strict parsing and validation, plus live bakes in the pinned
//! Blender runtime (ignored elsewhere).

use std::ffi::CStr;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use std::{env, fs};

use blr::pyo3::exceptions::PyValueError;
use blr::pyo3::types::PyDict;
use simforge_blender::bake::{BAKE_EXTENSION, BakeMap, BakeMapSpec, BakeSpec, UnbakedLinks};
use simforge_blender::{BlenderGenerator, bake};
use simforge_core::{
    AssetRecipe, CancellationToken, GenerationLimits, GenerationRequest, Generator, Material,
    OutputFormat, Seed,
};

#[test]
fn bake_extension_is_strict_and_validated() {
    let mut recipe = AssetRecipe::cube("bake", [1.0; 3]);
    recipe.extensions.insert(
        BAKE_EXTENSION.into(),
        serde_json::json!({"schema_version":2,"maps":[
            {"map":"base_color","resolution":16,"samples":1,"margin":0},
            {"map":"normal","resolution":32,"samples":4},
            {"map":"metallic","resolution":256,"samples":1},
            {"map":"emission","resolution":16,"samples":1,"margin":7}
        ],"unbaked_links":"use_default"}),
    );
    let spec = bake::parse_bake(&recipe)
        .expect("valid bake extension parses")
        .expect("bake extension is present");
    let mut expected_normal = BakeMapSpec::new(BakeMap::Normal, 32, 4);
    expected_normal.margin = None;
    let mut expected_base = BakeMapSpec::new(BakeMap::BaseColor, 16, 1);
    expected_base.margin = Some(0);
    assert_eq!(spec.maps[0], expected_base);
    assert_eq!(spec.maps[1], expected_normal);
    assert_eq!(spec.unbaked_links, UnbakedLinks::UseDefault);
    // The default margin matches legacy SimForge: max(1, resolution / 128).
    assert_eq!(spec.maps[1].effective_margin(), 1);
    assert_eq!(spec.maps[2].effective_margin(), 2);
    assert_eq!(spec.maps[3].effective_margin(), 7);
    // Rust-built specs serialize to the same accepted wire form.
    let mut built = BakeSpec::new(vec![
        BakeMapSpec::new(BakeMap::BaseColor, 256, 3),
        BakeMapSpec::new(BakeMap::Roughness, 128, 2),
    ]);
    built.unbaked_links = UnbakedLinks::UseDefault;
    recipe.extensions.insert(
        BAKE_EXTENSION.into(),
        serde_json::to_value(&built).expect("serialize bake spec"),
    );
    assert_eq!(
        bake::parse_bake(&recipe)
            .expect("serialized spec parses")
            .expect("bake extension is present"),
        built
    );
    recipe.extensions.insert(
        BAKE_EXTENSION.into(),
        serde_json::json!({"schema_version":2,"maps":[{"map":"base_color","resolution":16,"samples":1}]}),
    );
    assert_eq!(
        bake::parse_bake(&recipe)
            .expect("omitted policy parses")
            .expect("bake extension is present")
            .unbaked_links,
        UnbakedLinks::Reject
    );
}

#[test]
fn bake_extension_rejects_old_versions_and_invalid_maps() {
    let mut recipe = AssetRecipe::cube("bake", [1.0; 3]);
    for (invalid, reason) in [
        (
            serde_json::json!({"schema_version":1,"resolution":16,"samples":1,"margin":0,"maps":["BaseColor"]}),
            "schema 1 is rejected",
        ),
        (
            serde_json::json!({"schema_version":1,"maps":[{"map":"base_color","resolution":16,"samples":1}]}),
            "schema 1 with v2 body is rejected",
        ),
        (
            serde_json::json!({"schema_version":3,"maps":[{"map":"base_color","resolution":16,"samples":1}]}),
            "future schema",
        ),
        (
            serde_json::json!({"schema_version":2,"maps":[{"map":"base_color","resolution":15,"samples":1}]}),
            "resolution below 16",
        ),
        (
            serde_json::json!({"schema_version":2,"maps":[{"map":"base_color","resolution":16385,"samples":1}]}),
            "resolution above 16384",
        ),
        (
            serde_json::json!({"schema_version":2,"maps":[{"map":"base_color","resolution":16,"samples":0}]}),
            "zero samples",
        ),
        (
            serde_json::json!({"schema_version":2,"maps":[{"map":"base_color","resolution":16,"samples":1,"margin":8}]}),
            "margin at half the resolution",
        ),
        (serde_json::json!({"schema_version":2,"maps":[]}), "no maps"),
        (
            serde_json::json!({"schema_version":2,"maps":[
                {"map":"base_color","resolution":16,"samples":1},
                {"map":"base_color","resolution":32,"samples":1}
            ]}),
            "duplicate map",
        ),
        (
            serde_json::json!({"schema_version":2,"maps":[{"map":"BaseColor","resolution":16,"samples":1}]}),
            "schema 1 map spelling",
        ),
        (
            serde_json::json!({"schema_version":2,"maps":[{"map":"ambient_occlusion","resolution":16,"samples":1}]}),
            "unknown map",
        ),
        (
            serde_json::json!({"schema_version":2,"maps":[{"map":"base_color","resolution":16,"samples":1,"unknown":true}]}),
            "unknown map field",
        ),
        (
            serde_json::json!({"schema_version":2,"maps":[{"map":"base_color","resolution":16,"samples":1}],"unknown":true}),
            "unknown top-level field",
        ),
        (
            serde_json::json!({"schema_version":2,"maps":[{"map":"base_color","resolution":16,"samples":1}],"unbaked_links":"ignore"}),
            "unknown unbaked-link policy",
        ),
    ] {
        recipe.extensions.insert(BAKE_EXTENSION.into(), invalid);
        assert!(
            bake::parse_bake(&recipe).is_err(),
            "{reason} must be rejected"
        );
    }
}

#[test]
#[ignore = "requires the pinned Blender 5.2.2 and CPython 3.13 runtime"]
fn live_bake_rejects_buffers_over_the_artifact_limit_before_baking() {
    let generator = BlenderGenerator::try_new().expect("initialize Blender");
    let mut recipe = AssetRecipe::cube("bake-budget", [1.0; 3]);
    recipe.generator = "blender".into();
    // One retained 16384^2 float image plus its transient bake buffer needs 8 GiB, above the
    // default 4 GiB artifact limit.
    recipe.extensions.insert(
        BAKE_EXTENSION.into(),
        serde_json::json!({"schema_version":2,"maps":[{"map":"base_color","resolution":16384,"samples":1}]}),
    );
    let output = tempfile::tempdir().expect("temporary output");
    let formats = [OutputFormat::Glb];
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let request = GenerationRequest::new(
        &recipe,
        output.path(),
        &formats,
        Seed(1),
        &limits,
        &cancellation,
    );
    let error = generator
        .generate(&request)
        .expect_err("oversized bake must be rejected")
        .to_string();
    assert!(
        error.contains("8589934592 bytes") && error.contains("artifact byte limit"),
        "unexpected bake budget error: {error}"
    );
    assert!(!output.path().join("textures").exists());
}

#[test]
#[ignore = "requires the pinned Blender 5.2.2 and CPython 3.13 runtime"]
// Keep generation, pixel checks, and reimport checks in one live bake lifecycle.
#[allow(clippy::too_many_lines)]
fn live_bake_writes_pixels_and_baked_glb_material() {
    use blr::BlenderSession;
    use blr::pyo3::Python;
    use blr::pyo3::types::{PyAnyMethods, PyDictMethods};
    use blr::types::{Image, ImageExt};

    let generator = BlenderGenerator::try_new().expect("initialize Blender");
    let mut recipe = AssetRecipe::cube("bake-fixture", [1.0; 3]);
    recipe.generator = "blender".into();
    recipe.materials.insert(
        "red".into(),
        Material {
            base_color: [0.9, 0.1, 0.05, 1.0],
            metallic: 0.3,
            roughness: 0.35,
        },
    );
    recipe.objects[0].material = Some("red".into());
    recipe.extensions.insert(
        BAKE_EXTENSION.into(),
        serde_json::json!({"schema_version":2,"maps":[{"map":"base_color","resolution":16,"samples":1,"margin":0},{"map":"roughness","resolution":16,"samples":1,"margin":0},{"map":"normal","resolution":16,"samples":1,"margin":0}]}),
    );
    let output = tempfile::tempdir().expect("temporary output");
    let formats = [OutputFormat::Glb];
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let request = GenerationRequest::new(
        &recipe,
        output.path(),
        &formats,
        Seed(11),
        &limits,
        &cancellation,
    );
    let generated = generator.generate(&request).expect("bake and export");
    assert_eq!(
        generated
            .metadata
            .get("blender_bake_engine")
            .expect("bake reports its engine"),
        "cycles_cpu"
    );
    for map in ["base_color", "roughness", "normal"] {
        let image_path = output
            .path()
            .join(format!("textures/object_0000_{map}.png"));
        let png = fs::read(&image_path).expect("read baked PNG");
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(
            u32::from_be_bytes(
                png[16..20]
                    .try_into()
                    .expect("PNG width field has four bytes")
            ),
            16
        );
        assert_eq!(
            u32::from_be_bytes(
                png[20..24]
                    .try_into()
                    .expect("PNG height field has four bytes")
            ),
            16
        );
        // 8-bit RGB, as legacy SimForge delivered: IHDR bit depth 8, color type 2.
        assert_eq!(
            (png[24], png[25]),
            (8, 2),
            "{map} PNG bit depth and color type"
        );
    }
    if let Some(results_dir) = env::var_os("SIMFORGE_LIVE_OUTPUT") {
        let results_dir = PathBuf::from(results_dir);
        fs::create_dir_all(&results_dir).expect("create live results directory");
        fs::copy(
            output.path().join("textures/object_0000_base_color.png"),
            results_dir.join("bake-base-color.png"),
        )
        .expect("retain base-color bake result");
    }
    Python::attach(BlenderSession::from_attached)
        .expect("attach Blender for pixel inspection")
        .with_python(|access| {
            let image = Image::load(
                access,
                output.path().join("textures/object_0000_base_color.png"),
            )?;
            let pixels = image.read_pixels(access)?;
            assert_eq!(pixels.len(), 16 * 16 * 4);
            // An 8-bit image reads back its stored sRGB-encoded bytes; decode them to the
            // linear albedo the bake started from.
            let linear = |encoded: f32| {
                if encoded <= 0.04045 {
                    encoded / 12.92
                } else {
                    ((encoded + 0.055) / 1.055).powf(2.4)
                }
            };
            assert!(
                pixels.as_chunks::<4>().0.iter().any(|pixel| {
                    linear(pixel[0]) > 0.75 && linear(pixel[1]) < 0.25 && linear(pixel[2]) < 0.2
                }),
                "expected baked red diffuse pixels, observed no matching pixel"
            );
            let py = access.raw_python();
            let bpy = py.import("bpy")?;
            let existing_objects = bpy.getattr("data")?.getattr("objects")?;
            let existing_count = existing_objects.len()?;
            bpy.getattr("ops")?
                .getattr("import_scene")?
                .getattr("gltf")?
                .call(
                    (),
                    Some(&{
                        let kwargs = PyDict::new(py);
                        kwargs.set_item(
                            "filepath",
                            output
                                .path()
                                .join("bake-fixture.glb")
                                .to_string_lossy()
                                .as_ref(),
                        )?;
                        kwargs
                    }),
                )?;
            let imported = bpy.getattr("data")?.getattr("objects")?;
            let mut imported_baked_material = false;
            for (index, object) in imported.try_iter()?.enumerate() {
                if index < existing_count {
                    continue;
                }
                let object = object?;
                if object.getattr("type")?.extract::<String>()? != "MESH" {
                    continue;
                }
                for material in object.getattr("data")?.getattr("materials")?.try_iter()? {
                    let material = material?;
                    if material.is_none() || !material.getattr("use_nodes")?.extract::<bool>()? {
                        continue;
                    }
                    for node in material
                        .getattr("node_tree")?
                        .getattr("nodes")?
                        .try_iter()?
                    {
                        let node = node?;
                        if node.getattr("type")?.extract::<String>()? == "TEX_IMAGE"
                            && !node.getattr("image")?.is_none()
                        {
                            imported_baked_material = true;
                        }
                    }
                }
            }
            assert!(
                imported_baked_material,
                "reimported GLB must retain baked image material references"
            );
            Ok(())
        })
        .expect("inspect baked pixels");
    let glb = fs::read(output.path().join("bake-fixture.glb")).expect("read GLB");
    assert!(
        glb.windows(5).any(|bytes| bytes == b"image"),
        "GLB must include baked image/material references"
    );
    let json_length = u32::from_le_bytes(glb[12..16].try_into().expect("GLB JSON chunk length"));
    let document: serde_json::Value =
        serde_json::from_slice(&glb[20..20 + json_length as usize]).expect("GLB JSON");
    assert_eq!(
        document["materials"][0]["name"], "SimForgeMaterial_bake-fixture",
        "the baked material keeps its source name"
    );
    assert_eq!(document["meshes"][0]["name"], "bake-fixture_mesh");
    assert!(
        generated
            .artifacts
            .iter()
            .any(|artifact| artifact.path == Path::new("textures/object_0000_base_color.png"))
    );
}

#[test]
#[ignore = "requires the pinned Blender 5.2.2 and CPython 3.13 runtime"]
// Keep the scene setup, bake, and layout checks in one Blender session.
#[allow(clippy::too_many_lines)]
fn live_bake_unwraps_and_packs_uvs_like_the_legacy_baker() {
    use blr::pyo3::Python;
    use blr::pyo3::types::{PyAnyMethods, PyDict, PyDictMethods};
    use blr::{BlendProject, BlenderSession};
    use simforge_core::{AssetKind, GeometrySource, Mesh, ObjectSpec};

    Python::initialize();
    let session = Python::attach(BlenderSession::from_attached).expect("initialize Blender");
    let _project = BlendProject::empty(&session).expect("create empty project");
    session
        .with_python(|access| {
            let py = access.raw_python();
            let namespace = PyDict::new(py);
            namespace.set_item("bpy", py.import("bpy")?)?;
            // A closed cube has no boundary, so the minimum-stretch unwrap fails and Smart UV
            // Project splits it into its six faces. An open dome (a disk) unwraps as one island,
            // which Smart UV Project at 45 degrees would split.
            py.run(
                c"import math
material = bpy.data.materials.new('BakeUvMaterial')
material.use_nodes = True
bpy.ops.mesh.primitive_cube_add()
box = bpy.context.object
box.name = 'bake-uv-box'
box.data.materials.append(material)
rings, segments = 4, 12
verts = [(0.0, 0.0, 1.0)]
for ring in range(1, rings + 1):
    polar = ring * math.pi / (2 * rings)
    for segment in range(segments):
        azimuth = 2 * math.pi * segment / segments
        verts.append((math.sin(polar) * math.cos(azimuth), math.sin(polar) * math.sin(azimuth), math.cos(polar)))
faces = [(0, 1 + s, 1 + (s + 1) % segments) for s in range(segments)]
for ring in range(rings - 1):
    a = 1 + ring * segments
    b = a + segments
    faces += [(a + s, b + s, b + (s + 1) % segments, a + (s + 1) % segments) for s in range(segments)]
mesh = bpy.data.meshes.new('bake-uv-dome')
mesh.from_pydata(verts, [], faces)
mesh.materials.append(material)
dome = bpy.data.objects.new('bake-uv-dome', mesh)
bpy.context.scene.collection.objects.link(dome)
",
                Some(&namespace),
                Some(&namespace),
            )?;

            let objects = ["bake-uv-dome", "bake-uv-box"]
                .into_iter()
                .map(|name| {
                    ObjectSpec::new(
                        name,
                        GeometrySource::Mesh {
                            mesh: Mesh::new(Vec::new(), Vec::new()),
                        },
                    )
                })
                .collect();
            let mut recipe = AssetRecipe::new("bake-uv", AssetKind::Model, "blender", objects);
            recipe.extensions.insert(
                BAKE_EXTENSION.into(),
                serde_json::json!({"schema_version":2,"maps":[{"map":"base_color","resolution":16,"samples":1,"margin":0}]}),
            );
            let output = tempfile::tempdir().expect("temporary output");
            let formats = [OutputFormat::Glb];
            let limits = GenerationLimits::default();
            let cancellation = CancellationToken::new();
            let request = GenerationRequest::new(
                &recipe,
                output.path(),
                &formats,
                Seed(5),
                &limits,
                &cancellation,
            );
            let spec = bake::parse_bake(&recipe)
                .expect("valid bake extension parses")
                .expect("bake extension is present");
            bake::apply(&session, &request, &spec).expect("bake both objects");

            py.run(
                c"from bpy_extras import mesh_utils
layouts = {}
for name in ('bake-uv-dome', 'bake-uv-box'):
    mesh = bpy.data.objects[name].data
    coordinates = [value for loop in mesh.uv_layers.active.data for value in loop.uv]
    layouts[name] = (
        [layer.name for layer in mesh.uv_layers],
        mesh.uv_layers.active.name,
        [layer.name for layer in mesh.uv_layers if layer.active_render],
        len(mesh_utils.mesh_linked_uv_islands(mesh)),
        coordinates,
    )
",
                Some(&namespace),
                Some(&namespace),
            )?;
            let layouts = namespace
                .get_item("layouts")?
                .expect("inspection stores the UV layouts");
            for (name, expected_islands) in [("bake-uv-dome", 1), ("bake-uv-box", 6)] {
                let (layers, active, render, islands, coordinates): (
                    Vec<String>,
                    String,
                    Vec<String>,
                    usize,
                    Vec<f64>,
                ) = layouts.get_item(name)?.extract()?;
                assert_eq!(layers, ["SimForgeBakeUV"], "{name} UV layers");
                assert_eq!(active, "SimForgeBakeUV", "{name} active UV layer");
                assert_eq!(render, ["SimForgeBakeUV"], "{name} render UV layer");
                assert_eq!(islands, expected_islands, "{name} UV islands");
                assert!(
                    coordinates
                        .iter()
                        .all(|value| (-1e-6..=1.0 + 1e-6).contains(value)),
                    "{name} UVs must stay in the unit square"
                );
                let span = |axis: usize| {
                    let values = coordinates.iter().skip(axis).step_by(2);
                    values.clone().copied().fold(f64::NEG_INFINITY, f64::max)
                        - values.copied().fold(f64::INFINITY, f64::min)
                };
                assert!(
                    span(0).max(span(1)) >= 0.9,
                    "{name} islands must be packed to fill the unit square, spans {} and {}",
                    span(0),
                    span(1)
                );
            }
            Ok(())
        })
        .expect("bake and inspect UV layouts");
}

#[test]
#[ignore = "requires the pinned Blender 5.2.2 and CPython 3.13 runtime"]
fn live_bake_error_restores_metallic_and_removes_temporary_nodes() {
    use blr::pyo3::Python;
    use blr::pyo3::types::{PyAnyMethods, PyDict, PyDictMethods};
    use blr::{BlendProject, BlenderSession};

    Python::initialize();
    let session = Python::attach(BlenderSession::from_attached).expect("initialize Blender");
    let _project = BlendProject::empty(&session).expect("create empty project");
    session
        .with_python(|access| {
            let py = access.raw_python();
            let bpy = py.import("bpy")?;
            bpy.getattr("ops")?
                .getattr("mesh")?
                .getattr("primitive_cube_add")?
                .call0()?;
            let object = bpy.getattr("context")?.getattr("object")?;
            object.setattr("name", "bake-error-fixture")?;
            let material = bpy
                .getattr("data")?
                .getattr("materials")?
                .call_method1("new", ("BakeErrorMaterial",))?;
            material.setattr("use_nodes", true)?;
            let metallic = material
                .getattr("node_tree")?
                .getattr("nodes")?
                .get_item("Principled BSDF")?
                .getattr("inputs")?
                .get_item("Metallic")?;
            metallic.setattr("default_value", 0.7)?;
            object
                .getattr("data")?
                .getattr("materials")?
                .call_method1("append", (&material,))?;
            // `bpy.ops.object` is rebuilt on every access, so shadow it with a
            // module attribute that delegates everything except `bake`.
            let namespace = PyDict::new(py);
            namespace.set_item("bpy", &bpy)?;
            py.run(
                c"class _FailingObjectOps:\n    def __init__(self, real):\n        self._real = real\n    def __getattr__(self, name):\n        return getattr(self._real, name)\n    def bake(self, **kwargs):\n        raise RuntimeError('injected bake failure')\nbpy.ops.object = _FailingObjectOps(bpy.ops.object)\n",
                Some(&namespace),
                Some(&namespace),
            )?;

            let mut recipe = AssetRecipe::cube("bake-error-fixture", [1.0; 3]);
            recipe.objects[0].name = "bake-error-fixture".into();
            recipe.extensions.insert(
                BAKE_EXTENSION.into(),
                serde_json::json!({"schema_version":2,"maps":[{"map":"base_color","resolution":16,"samples":1,"margin":0}]}),
            );
            let output = tempfile::tempdir().expect("temporary output");
            let formats = [OutputFormat::Glb];
            let limits = GenerationLimits::default();
            let cancellation = CancellationToken::new();
            let request = GenerationRequest::new(
                &recipe,
                output.path(),
                &formats,
                Seed(43),
                &limits,
                &cancellation,
            );
            let spec = bake::parse_bake(&recipe)
                .expect("valid bake extension parses")
                .expect("bake extension is present");
            let result = bake::apply(&session, &request, &spec);
            py.run(c"del bpy.ops.object\n", Some(&namespace), Some(&namespace))?;
            let error = result.expect_err("injected Blender bake failure must propagate");
            assert!(
                error.to_string().contains("injected bake failure"),
                "unexpected bake error: {error}"
            );

            let metallic_value: f64 = metallic.getattr("default_value")?.extract()?;
            assert!((metallic_value - 0.7).abs() < 0.001);
            let mut image_nodes = 0;
            for node in material.getattr("node_tree")?.getattr("nodes")?.try_iter()? {
                if node?.getattr("type")?.extract::<String>()? == "TEX_IMAGE" {
                    image_nodes += 1;
                }
            }
            assert_eq!(image_nodes, 0, "temporary bake image nodes must be removed");
            Ok(())
        })
        .expect("inject bake failure and verify cleanup");
}

#[test]
#[ignore = "requires the pinned Blender 5.2.2 and CPython 3.13 runtime"]
fn live_bake_metallic_converts_a_linked_color_like_the_metallic_socket() {
    use blr::pyo3::Python;
    use blr::pyo3::types::{PyAnyMethods, PyDict, PyDictMethods};
    use blr::{BlendProject, BlenderSession};

    Python::initialize();
    let session = Python::attach(BlenderSession::from_attached).expect("initialize Blender");
    let _project = BlendProject::empty(&session).expect("create empty project");
    session
        .with_python(|access| {
            let py = access.raw_python();
            let namespace = PyDict::new(py);
            namespace.set_item("bpy", py.import("bpy")?)?;
            // A color linked to the float Metallic socket is converted to its luminance.
            py.run(
                c"bpy.ops.mesh.primitive_cube_add()\nobject = bpy.context.object\nobject.name = 'metallic-color-fixture'\nmaterial = bpy.data.materials.new('MetallicColorMaterial')\nmaterial.use_nodes = True\ntree = material.node_tree\nrgb = tree.nodes.new('ShaderNodeRGB')\nrgb.outputs[0].default_value = (0.2, 0.4, 0.6, 1.0)\ntree.links.new(rgb.outputs[0], tree.nodes['Principled BSDF'].inputs['Metallic'])\nobject.data.materials.append(material)\n",
                Some(&namespace),
                Some(&namespace),
            )?;

            let mut recipe = AssetRecipe::cube("metallic-color-fixture", [1.0; 3]);
            recipe.objects[0].name = "metallic-color-fixture".into();
            recipe.extensions.insert(
                BAKE_EXTENSION.into(),
                serde_json::json!({"schema_version":2,"maps":[{"map":"metallic","resolution":16,"samples":1,"margin":0}]}),
            );
            let output = tempfile::tempdir().expect("temporary output");
            let formats = [OutputFormat::Glb];
            let limits = GenerationLimits::default();
            let cancellation = CancellationToken::new();
            let request = GenerationRequest::new(
                &recipe,
                output.path(),
                &formats,
                Seed(5),
                &limits,
                &cancellation,
            );
            let spec = bake::parse_bake(&recipe)
                .expect("valid bake extension parses")
                .expect("bake extension is present");
            bake::apply(&session, &request, &spec).expect("bake linked metallic color");

            namespace.set_item(
                "path",
                output
                    .path()
                    .join("textures/object_0000_metallic.png")
                    .to_string_lossy()
                    .as_ref(),
            )?;
            py.run(
                c"image = bpy.data.images.load(path, check_existing=False)\nimage.colorspace_settings.name = 'Non-Color'\npixels = list(image.pixels)\n",
                Some(&namespace),
                Some(&namespace),
            )?;
            let pixels: Vec<f32> = namespace
                .get_item("pixels")?
                .expect("pixels were read")
                .extract()?;
            assert_eq!(pixels.len(), 16 * 16 * 4);
            let pixels = pixels.as_chunks::<4>().0;
            for pixel in pixels {
                assert!(
                    (pixel[0] - pixel[1]).abs() < 0.01 && (pixel[1] - pixel[2]).abs() < 0.01,
                    "metallic map must be grayscale, observed {pixel:?}"
                );
            }
            // Rec. 709 luminance of (0.2, 0.4, 0.6) is 0.372.
            assert!(
                pixels.iter().any(|pixel| (pixel[0] - 0.372).abs() < 0.03),
                "expected baked luminance near 0.372"
            );
            Ok(())
        })
        .expect("bake and inspect linked metallic color");
}

#[test]
#[ignore = "requires the pinned Blender 5.2.2 and CPython 3.13 runtime"]
// Keep material setup, baking, and evaluated-output assertions together.
#[allow(clippy::too_many_lines)]
fn live_bake_replaces_surface_connected_principled_not_first_node() {
    use blr::pyo3::Python;
    use blr::pyo3::types::PyAnyMethods;
    use blr::{BlendProject, BlenderSession};

    Python::initialize();
    let session = Python::attach(BlenderSession::from_attached).expect("initialize Blender");
    let project = BlendProject::empty(&session).expect("create empty project");
    session
        .with_python(|access| {
            let py = access.raw_python();
            let bpy = py.import("bpy")?;
            bpy.getattr("ops")?
                .getattr("mesh")?
                .getattr("primitive_cube_add")?
                .call0()?;
            let object = bpy.getattr("context")?.getattr("object")?;
            object.setattr("name", "unused-first")?;
            let material = bpy
                .getattr("data")?
                .getattr("materials")?
                .call_method1("new", ("UnusedFirstFixture",))?;
            material.setattr("use_nodes", true)?;
            let tree = material.getattr("node_tree")?;
            let nodes = tree.getattr("nodes")?;
            let links = tree.getattr("links")?;
            let output = nodes.get_item("Material Output")?;
            let surface = output.getattr("inputs")?.get_item("Surface")?;
            for link in surface.getattr("links")?.try_iter()? {
                links.call_method1("remove", (link?,))?;
            }
            let first = nodes.get_item("Principled BSDF")?;
            first
                .getattr("inputs")?
                .get_item("Base Color")?
                .setattr("default_value", [0.0_f32, 0.0, 1.0, 1.0])?;
            let active = nodes.call_method1("new", ("ShaderNodeBsdfPrincipled",))?;
            active
                .getattr("inputs")?
                .get_item("Base Color")?
                .setattr("default_value", [0.9_f32, 0.1, 0.05, 1.0])?;
            links.call_method1(
                "new",
                (active.getattr("outputs")?.get_item("BSDF")?, surface),
            )?;
            object
                .getattr("data")?
                .getattr("materials")?
                .call_method1("append", (&material,))?;
            Ok(())
        })
        .expect("create material with unused first Principled");

    let mut recipe = AssetRecipe::cube("unused-first", [1.0; 3]);
    recipe.objects[0].name = "unused-first".into();
    recipe.extensions.insert(
        BAKE_EXTENSION.into(),
        serde_json::json!({"schema_version":2,"maps":[{"map":"base_color","resolution":16,"samples":1,"margin":0}]}),
    );
    let output_dir = tempfile::tempdir().expect("temporary output");
    let formats = [OutputFormat::Glb];
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let request = GenerationRequest::new(
        &recipe,
        output_dir.path(),
        &formats,
        Seed(29),
        &limits,
        &cancellation,
    );
    let bake = bake::parse_bake(&recipe)
        .expect("valid bake extension parses")
        .expect("bake extension is present");
    bake::apply(&session, &request, &bake).expect("bake active shader");
    let glb = output_dir.path().join("unused-first.glb");
    project.export_default(&glb).expect("export baked material");
    session
        .with_python(|access| {
            let py = access.raw_python();
            let bpy = py.import("bpy")?;
            let object = bpy
                .getattr("data")?
                .getattr("objects")?
                .get_item("unused-first")?;
            let mesh = object.getattr("data")?;
            let material_index = mesh
                .getattr("polygons")?
                .get_item(0)?
                .getattr("material_index")?
                .extract::<usize>()?;
            let material = mesh.getattr("materials")?.get_item(material_index)?;
            let tree = material.getattr("node_tree")?;
            let nodes = tree.getattr("nodes")?;
            let mut output = None;
            for node in nodes.try_iter()? {
                let node = node?;
                if node.getattr("type")?.extract::<String>()? == "OUTPUT_MATERIAL"
                    && node.getattr("is_active_output")?.extract::<bool>()?
                {
                    output = Some(node);
                    break;
                }
            }
            let surface = output
                .ok_or_else(|| PyValueError::new_err("active output missing"))?
                .getattr("inputs")?
                .get_item("Surface")?;
            let output_links = surface.getattr("links")?;
            assert_eq!(output_links.len()?, 1);
            let shader = output_links.get_item(0)?.getattr("from_node")?;
            assert_eq!(
                shader.getattr("type")?.extract::<String>()?,
                "BSDF_PRINCIPLED"
            );
            let base_color = shader.getattr("inputs")?.get_item("Base Color")?;
            assert!(base_color.getattr("is_linked")?.extract::<bool>()?);
            let image_node = base_color
                .getattr("links")?
                .get_item(0)?
                .getattr("from_node")?;
            assert_eq!(
                image_node.getattr("type")?.extract::<String>()?,
                "TEX_IMAGE"
            );
            let image_path: String = image_node
                .getattr("image")?
                .getattr("filepath")?
                .extract()?;
            assert!(image_path.contains("object_0000_base_color.png"));
            Ok(())
        })
        .expect("verify active output uses baked image");
    assert!(glb.is_file());
}

#[test]
#[ignore = "requires the pinned Blender 5.2.2 and CPython 3.13 runtime"]
fn live_bake_walks_shared_mix_shader_inputs_once() {
    use blr::pyo3::Python;
    use blr::pyo3::types::PyAnyMethods;
    use blr::{BlendProject, BlenderSession};

    // Each Mix Shader takes both shader inputs from the previous one, so a walk that follows
    // every path visits 2^40 nodes; a walk that skips walked nodes visits each once.
    const MIX_CHAIN: usize = 40;
    Python::initialize();
    let session = Python::attach(BlenderSession::from_attached).expect("initialize Blender");
    let _project = BlendProject::empty(&session).expect("create empty project");
    session
        .with_python(|access| {
            let py = access.raw_python();
            let bpy = py.import("bpy")?;
            bpy.getattr("ops")?
                .getattr("mesh")?
                .getattr("primitive_cube_add")?
                .call0()?;
            let object = bpy.getattr("context")?.getattr("object")?;
            object.setattr("name", "mix-chain")?;
            let material = bpy
                .getattr("data")?
                .getattr("materials")?
                .call_method1("new", ("MixChainFixture",))?;
            material.setattr("use_nodes", true)?;
            let tree = material.getattr("node_tree")?;
            let nodes = tree.getattr("nodes")?;
            let links = tree.getattr("links")?;
            let surface = nodes
                .get_item("Material Output")?
                .getattr("inputs")?
                .get_item("Surface")?;
            let mut previous = nodes
                .get_item("Principled BSDF")?
                .getattr("outputs")?
                .get_item("BSDF")?;
            for _ in 0..MIX_CHAIN {
                let mix = nodes.call_method1("new", ("ShaderNodeMixShader",))?;
                let inputs = mix.getattr("inputs")?;
                links.call_method1("new", (&previous, inputs.get_item(1)?))?;
                links.call_method1("new", (&previous, inputs.get_item(2)?))?;
                previous = mix.getattr("outputs")?.get_item("Shader")?;
            }
            links.call_method1("new", (&previous, &surface))?;
            object
                .getattr("data")?
                .getattr("materials")?
                .call_method1("append", (&material,))?;
            Ok(())
        })
        .expect("create Mix Shader chain material");

    let mut recipe = AssetRecipe::cube("mix-chain", [1.0; 3]);
    recipe.objects[0].name = "mix-chain".into();
    recipe.extensions.insert(
        BAKE_EXTENSION.into(),
        serde_json::json!({"schema_version":2,"maps":[{"map":"base_color","resolution":16,"samples":1,"margin":0}]}),
    );
    let output_dir = tempfile::tempdir().expect("temporary output");
    let formats = [OutputFormat::Glb];
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let request = GenerationRequest::new(
        &recipe,
        output_dir.path(),
        &formats,
        Seed(31),
        &limits,
        &cancellation,
    );
    let bake = bake::parse_bake(&recipe)
        .expect("valid bake extension parses")
        .expect("bake extension is present");
    let started = Instant::now();
    bake::apply(&session, &request, &bake).expect("bake through the Mix Shader chain");
    assert!(
        started.elapsed() < Duration::from_secs(120),
        "bake took {:?}",
        started.elapsed()
    );
    assert!(
        output_dir
            .path()
            .join("textures/object_0000_base_color.png")
            .is_file()
    );
}

#[test]
#[ignore = "requires the pinned Blender 5.2.2 and CPython 3.13 runtime"]
// Keep evaluated material fixture setup, bake, export, and verification together.
#[allow(clippy::too_many_lines)]
fn live_bake_uses_geometry_nodes_evaluated_material_slots() {
    use blr::pyo3::Python;
    use blr::pyo3::types::PyAnyMethods;
    use blr::{BlendProject, BlenderSession};

    Python::initialize();
    let session = Python::attach(BlenderSession::from_attached).expect("initialize Blender");
    let project = BlendProject::empty(&session).expect("create empty project");
    session
        .with_python(|access| {
            let py = access.raw_python();
            let bpy = py.import("bpy")?;
            bpy.getattr("ops")?
                .getattr("mesh")?
                .getattr("primitive_cube_add")?
                .call0()?;
            let object = bpy.getattr("context")?.getattr("object")?;
            object.setattr("name", "gn-material-override")?;
            let materials = bpy.getattr("data")?.getattr("materials")?;
            let source = materials.call_method1("new", ("SourceMaterial",))?;
            source.setattr("use_nodes", true)?;
            object
                .getattr("data")?
                .getattr("materials")?
                .call_method1("append", (&source,))?;

            let evaluated = materials.call_method1("new", ("EvaluatedMaterial",))?;
            evaluated.setattr("use_nodes", true)?;
            let shader = evaluated
                .getattr("node_tree")?
                .getattr("nodes")?
                .get_item("Principled BSDF")?;
            shader
                .getattr("inputs")?
                .get_item("Base Color")?
                .setattr("default_value", [0.1_f32, 0.8, 0.2, 1.0])?;
            shader
                .getattr("inputs")?
                .get_item("Metallic")?
                .setattr("default_value", 0.7)?;

            let group = bpy
                .getattr("data")?
                .getattr("node_groups")?
                .call_method1("new", ("BakeMaterialOverride", "GeometryNodeTree"))?;
            let interface = group.getattr("interface")?;
            interface.call_method(
                "new_socket",
                (),
                Some(&{
                    let kwargs = PyDict::new(py);
                    kwargs.set_item("name", "Geometry")?;
                    kwargs.set_item("in_out", "INPUT")?;
                    kwargs.set_item("socket_type", "NodeSocketGeometry")?;
                    kwargs
                }),
            )?;
            interface.call_method(
                "new_socket",
                (),
                Some(&{
                    let kwargs = PyDict::new(py);
                    kwargs.set_item("name", "Geometry")?;
                    kwargs.set_item("in_out", "OUTPUT")?;
                    kwargs.set_item("socket_type", "NodeSocketGeometry")?;
                    kwargs
                }),
            )?;
            let nodes = group.getattr("nodes")?;
            let input = nodes.call_method1("new", ("NodeGroupInput",))?;
            let output = nodes.call_method1("new", ("NodeGroupOutput",))?;
            let set_material = nodes.call_method1("new", ("GeometryNodeSetMaterial",))?;
            set_material
                .getattr("inputs")?
                .get_item("Material")?
                .setattr("default_value", &evaluated)?;
            let links = group.getattr("links")?;
            links.call_method1(
                "new",
                (
                    input.getattr("outputs")?.get_item("Geometry")?,
                    set_material.getattr("inputs")?.get_item("Geometry")?,
                ),
            )?;
            links.call_method1(
                "new",
                (
                    set_material.getattr("outputs")?.get_item("Geometry")?,
                    output.getattr("inputs")?.get_item("Geometry")?,
                ),
            )?;
            let modifier = object
                .getattr("modifiers")?
                .call_method1("new", ("Override", "NODES"))?;
            modifier.setattr("node_group", &group)?;
            Ok(())
        })
        .expect("create GN material override fixture");

    let mut recipe = AssetRecipe::cube("gn-material-override", [1.0; 3]);
    recipe.objects[0].name = "gn-material-override".into();
    recipe.extensions.insert(
        BAKE_EXTENSION.into(),
        serde_json::json!({"schema_version":2,"maps":[{"map":"base_color","resolution":16,"samples":1,"margin":0}]}),
    );
    let output_dir = tempfile::tempdir().expect("temporary output");
    let formats = [OutputFormat::Glb];
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let request = GenerationRequest::new(
        &recipe,
        output_dir.path(),
        &formats,
        Seed(31),
        &limits,
        &cancellation,
    );
    let bake = bake::parse_bake(&recipe)
        .expect("valid bake extension parses")
        .expect("bake extension is present");
    bake::apply(&session, &request, &bake).expect("bake evaluated material");
    project
        .export_default(output_dir.path().join("gn-material-override.glb"))
        .expect("export baked material");
    session
        .with_python(|access| {
            let bpy = access.raw_python().import("bpy")?;
            let object = bpy
                .getattr("data")?
                .getattr("objects")?
                .get_item("gn-material-override")?;
            let mesh = object.getattr("data")?;
            let material_index = mesh
                .getattr("polygons")?
                .get_item(0)?
                .getattr("material_index")?
                .extract::<usize>()?;
            let materials = mesh.getattr("materials")?;
            let mut descriptions = Vec::new();
            for index in 0..materials.len()? {
                let slot = materials.get_item(index)?;
                let slot_name: String = slot.getattr("name")?.extract()?;
                let slot_shader = slot
                    .getattr("node_tree")?
                    .getattr("nodes")?
                    .get_item("Principled BSDF")?;
                let slot_metallic: f64 = slot_shader
                    .getattr("inputs")?
                    .get_item("Metallic")?
                    .getattr("default_value")?
                    .extract()?;
                descriptions.push(format!("{index}:{slot_name} metallic={slot_metallic}"));
            }
            let material = materials.get_item(material_index)?;
            let nodes = material.getattr("node_tree")?.getattr("nodes")?;
            let mut active_output = None;
            for node in nodes.try_iter()? {
                let node = node?;
                if node.getattr("type")?.extract::<String>()? == "OUTPUT_MATERIAL"
                    && node.getattr("is_active_output")?.extract::<bool>()?
                {
                    active_output = Some(node);
                    break;
                }
            }
            let surface = active_output
                .ok_or_else(|| PyValueError::new_err("active output missing"))?
                .getattr("inputs")?
                .get_item("Surface")?;
            let shader = surface
                .getattr("links")?
                .get_item(0)?
                .getattr("from_node")?;
            let shader_inputs = shader.getattr("inputs")?;
            let metallic = shader_inputs
                .get_item("Metallic")?
                .getattr("default_value")?
                .extract::<f64>()?;
            assert!(
                (metallic - 0.7).abs() < 0.001,
                "polygon index {material_index}, evaluated metallic {metallic}, slots: {}",
                descriptions.join(", ")
            );
            let base_color_input = shader_inputs.get_item("Base Color")?;
            assert!(base_color_input.getattr("is_linked")?.extract::<bool>()?);
            let image_node = base_color_input
                .getattr("links")?
                .get_item(0)?
                .getattr("from_node")?;
            let image_path: String = image_node
                .getattr("image")?
                .getattr("filepath")?
                .extract()?;
            assert!(image_path.contains("object_0000_base_color.png"));
            Ok(())
        })
        .expect("verify evaluated material delivery");
}

#[test]
#[ignore = "requires the pinned Blender 5.2.2 and CPython 3.13 runtime"]
fn live_bake_delivers_a_black_emission_map_for_a_non_emissive_material() {
    use blr::BlenderSession;
    use blr::pyo3::Python;
    use blr::types::{Image, ImageExt};

    let generator = BlenderGenerator::try_new().expect("initialize Blender");
    let mut recipe = AssetRecipe::cube("glow-fixture", [1.0; 3]);
    recipe.generator = "blender".into();
    recipe.materials.insert(
        "plain".into(),
        Material {
            base_color: [0.2, 0.6, 0.9, 1.0],
            metallic: 0.0,
            roughness: 0.5,
        },
    );
    recipe.objects[0].material = Some("plain".into());
    recipe.extensions.insert(
        BAKE_EXTENSION.into(),
        serde_json::json!({"schema_version":2,"maps":[{"map":"emission","resolution":16,"samples":1}]}),
    );
    let output = tempfile::tempdir().expect("temporary output");
    let formats = [OutputFormat::Glb];
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let request = GenerationRequest::new(
        &recipe,
        output.path(),
        &formats,
        Seed(2),
        &limits,
        &cancellation,
    );
    let generated = generator.generate(&request).expect("bake emission");
    assert_eq!(
        generated
            .metadata
            .get("blender_bake_maps")
            .expect("bake reports its maps"),
        "emission:16:1:1",
        "map, resolution, samples and the default margin"
    );
    let image_path = output.path().join("textures/object_0000_emission.png");
    let png = fs::read(&image_path).expect("read baked emission PNG");
    assert_eq!((png[24], png[25]), (8, 2), "emission PNG is 8-bit RGB");
    Python::attach(BlenderSession::from_attached)
        .expect("attach Blender for pixel inspection")
        .with_python(|access| {
            let pixels = Image::load(access, &image_path)?.read_pixels(access)?;
            assert_eq!(pixels.len(), 16 * 16 * 4, "a 16 by 16 RGBA read-back");
            assert!(
                pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .all(|pixel| pixel[0] < 0.01 && pixel[1] < 0.01 && pixel[2] < 0.01),
                "a material without emission bakes to black"
            );
            Ok(())
        })
        .expect("inspect emission pixels");
}

/// Run `setup` (Python that creates the object `name` in an empty project), bake a 16-pixel
/// roughness map for it, run `inspect` and return the map's red channel per pixel together
/// with the value `inspect` left in `result`.
fn live_roughness_bake(name: &str, setup: &CStr, inspect: &CStr) -> (Vec<f32>, String) {
    use blr::pyo3::Python;
    use blr::pyo3::types::{PyAnyMethods, PyDictMethods};
    use blr::{BlendProject, BlenderSession};

    Python::initialize();
    let session = Python::attach(BlenderSession::from_attached).expect("initialize Blender");
    let _project = BlendProject::empty(&session).expect("create empty project");
    session
        .with_python(|access| {
            let py = access.raw_python();
            let namespace = PyDict::new(py);
            namespace.set_item("bpy", py.import("bpy")?)?;
            namespace.set_item("name", name)?;
            py.run(setup, Some(&namespace), Some(&namespace))?;

            let mut recipe = AssetRecipe::cube(name, [1.0; 3]);
            recipe.objects[0].name = name.into();
            recipe.extensions.insert(
                BAKE_EXTENSION.into(),
                serde_json::json!({"schema_version":2,"maps":[{"map":"roughness","resolution":16,"samples":1,"margin":0}]}),
            );
            let output = tempfile::tempdir().expect("temporary output");
            let formats = [OutputFormat::Glb];
            let limits = GenerationLimits::default();
            let cancellation = CancellationToken::new();
            let request =
                GenerationRequest::new(&recipe, output.path(), &formats, Seed(0), &limits, &cancellation);
            let spec = bake::parse_bake(&recipe)
                .expect("valid bake extension parses")
                .expect("bake extension is present");
            bake::apply(&session, &request, &spec)
                .map_err(|error| PyValueError::new_err(error.to_string()))?;

            namespace.set_item(
                "path",
                output
                    .path()
                    .join("textures/object_0000_roughness.png")
                    .to_string_lossy()
                    .as_ref(),
            )?;
            py.run(
                c"image = bpy.data.images.load(path, check_existing=False)\nimage.colorspace_settings.name = 'Non-Color'\npixels = list(image.pixels)[0::4]\n",
                Some(&namespace),
                Some(&namespace),
            )?;
            py.run(inspect, Some(&namespace), Some(&namespace))?;
            let pixels: Vec<f32> = namespace.get_item("pixels")?.expect("pixels were read").extract()?;
            let result: String = namespace.get_item("result")?.expect("inspection result").extract()?;
            assert_eq!(pixels.len(), 16 * 16, "a 16-pixel map has 256 texels");
            Ok((pixels, result))
        })
        .expect("bake and inspect roughness")
}

#[test]
#[ignore = "requires the pinned Blender 5.2.2 and CPython 3.13 runtime"]
fn live_bake_traces_the_surface_through_a_shader_node_group() {
    // The only Principled BSDF sits inside a node group linked to the Material Output.
    let (pixels, slots) = live_roughness_bake(
        "group-fixture",
        c"bpy.ops.mesh.primitive_cube_add()\nobject = bpy.context.object\nobject.name = name\ngroup = bpy.data.node_groups.new('SurfaceGroup', 'ShaderNodeTree')\ngroup.interface.new_socket('Shader', in_out='OUTPUT', socket_type='NodeSocketShader')\nprincipled = group.nodes.new('ShaderNodeBsdfPrincipled')\nprincipled.inputs['Roughness'].default_value = 0.8\ngroup_output = group.nodes.new('NodeGroupOutput')\ngroup.links.new(principled.outputs['BSDF'], group_output.inputs['Shader'])\nmaterial = bpy.data.materials.new('GroupedMaterial')\nmaterial.use_nodes = True\nnodes = material.node_tree.nodes\nfor node in list(nodes):\n    if node.type != 'OUTPUT_MATERIAL':\n        nodes.remove(node)\noutput = next(node for node in nodes if node.type == 'OUTPUT_MATERIAL')\ngroup_node = nodes.new('ShaderNodeGroup')\ngroup_node.node_tree = group\nmaterial.node_tree.links.new(group_node.outputs['Shader'], output.inputs['Surface'])\nobject.data.materials.append(material)\n",
        c"result = ','.join(slot.material.name for slot in bpy.data.objects[name].material_slots)\n",
    );
    assert!(
        pixels.iter().any(|value| (value - 0.8).abs() < 0.02),
        "the grouped Principled roughness 0.8 must be baked"
    );
    assert_eq!(
        slots, "GroupedMaterial",
        "the baked copy takes the source's name"
    );
}

#[test]
#[ignore = "requires the pinned Blender 5.2.2 and CPython 3.13 runtime"]
fn live_bake_gives_used_empty_slots_the_default_surface_and_drops_unused_ones() {
    // Slot 0 is empty and used by every face; slot 1 is empty and unused.
    let (pixels, slots) = live_roughness_bake(
        "empty-slot-fixture",
        c"bpy.ops.mesh.primitive_cube_add()\nobject = bpy.context.object\nobject.name = name\nobject.data.materials.append(None)\nobject.data.materials.append(None)\n",
        c"result = ','.join(slot.material.name for slot in bpy.data.objects[name].material_slots) + '|' + str('SimForgeDefaultSurface.simforge-bake-source' in bpy.data.materials)\n",
    );
    // Blender's default Principled BSDF has roughness 0.5.
    assert!(
        pixels.iter().any(|value| (value - 0.5).abs() < 0.02),
        "faces in an empty slot bake Blender's default surface"
    );
    assert_eq!(
        slots, "SimForgeDefaultSurface|True",
        "the unused empty slot is removed and the used one gets the default surface"
    );
}
