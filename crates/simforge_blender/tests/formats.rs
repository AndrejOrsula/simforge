//! Live Blender exports in every format: signatures, geometry, materials, mesh names, scene
//! restoration and USDZ timestamps, in the pinned runtime (ignored elsewhere).

use std::collections::BTreeSet;
use std::path::Path;
use std::{fs, str};

use simforge_blender::BlenderGenerator;
use simforge_core::{
    AssetRecipe, CancellationToken, GenerationLimits, GenerationOutput, GenerationRequest,
    Generator, GeometrySource, OutputFormat, Seed,
};

const FIXTURE: &str = include_str!("../../simforge/tests/fixtures/asymmetric.json");

fn fixture() -> AssetRecipe {
    let mut recipe: AssetRecipe = serde_json::from_str(FIXTURE).expect("parse asymmetric fixture");
    recipe.generator = "blender".into();
    recipe
}

fn generate(
    generator: &BlenderGenerator,
    recipe: &AssetRecipe,
    output: &Path,
    formats: &[OutputFormat],
) -> GenerationOutput {
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    generator
        .generate(&GenerationRequest::new(
            recipe,
            output,
            formats,
            Seed(31),
            &limits,
            &cancellation,
        ))
        .expect("Blender generation succeeds")
}

fn assert_fixture_metrics(output: &GenerationOutput) {
    assert_eq!(output.metrics.objects, 2, "asymmetric fixture object count");
    assert_eq!(
        output.metrics.vertices, 16,
        "asymmetric fixture vertex count"
    );
    assert_eq!(
        output.metrics.triangles, 24,
        "asymmetric fixture triangle count"
    );
    let bounds = output.metrics.bounds.expect("evaluated bounds");
    for (actual, expected) in bounds.min.into_iter().zip([-3.5, -1.5, -5.0]) {
        assert!((actual - expected).abs() < 1e-5, "min bounds: {bounds:?}");
    }
    for (actual, expected) in bounds.max.into_iter().zip([2.0, 4.0, 4.75]) {
        assert!((actual - expected).abs() < 1e-5, "max bounds: {bounds:?}");
    }
}

fn assert_reimported_fixture_metrics(output: &GenerationOutput, format: OutputFormat) {
    assert!(
        output.metrics.objects >= 1,
        "{format:?} importer created no mesh objects"
    );
    assert!(
        output.metrics.vertices >= 16,
        "{format:?} importer lost fixture geometry: {output:?}"
    );
    assert_eq!(
        output.metrics.triangles, 24,
        "{format:?} importer changed fixture triangle count"
    );
    let bounds = output.metrics.bounds.expect("reimported geometry bounds");
    let tolerance = 1e-3;
    for (actual, expected) in bounds.min.into_iter().zip([-3.5, -1.5, -5.0]) {
        assert!(
            (actual - expected).abs() < tolerance,
            "{format:?} reimported min bounds {bounds:?}, expected [-3.5, -1.5, -5.0]"
        );
    }
    for (actual, expected) in bounds.max.into_iter().zip([2.0, 4.0, 4.75]) {
        assert!(
            (actual - expected).abs() < tolerance,
            "{format:?} reimported max bounds {bounds:?}, expected [2.0, 4.0, 4.75]"
        );
    }
}

fn artifact(output: &GenerationOutput, format: OutputFormat) -> &Path {
    output
        .artifacts
        .iter()
        .find(|artifact| {
            artifact.format == format
                && artifact.path.extension().is_some_and(|ext| {
                    ext.eq_ignore_ascii_case(match format {
                        OutputFormat::Glb => "glb",
                        OutputFormat::Gltf => "gltf",
                        OutputFormat::Blend => "blend",
                        OutputFormat::Obj => "obj",
                        OutputFormat::Ply => "ply",
                        OutputFormat::Stl => "stl",
                        OutputFormat::Abc => "abc",
                        OutputFormat::Fbx => "fbx",
                        OutputFormat::Usd => "usd",
                        OutputFormat::Usda => "usda",
                        OutputFormat::Usdc => "usdc",
                        OutputFormat::Usdz => "usdz",
                        OutputFormat::Sdf => "sdf",
                        _ => panic!("unsupported Blender output format {format:?}"),
                    })
                })
        })
        .map_or_else(
            || {
                panic!(
                    "missing primary {format:?} artifact: {:?}",
                    output.artifacts
                )
            },
            |artifact| artifact.path.as_path(),
        )
}

fn assert_signature(path: &Path, format: OutputFormat) {
    let bytes = fs::read(path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    assert!(!bytes.is_empty(), "empty artifact {}", path.display());
    match format {
        OutputFormat::Glb => assert_eq!(&bytes[..4], b"glTF", "GLB magic"),
        OutputFormat::Gltf => {
            let json: serde_json::Value = serde_json::from_slice(&bytes).expect("glTF JSON");
            assert_eq!(json["asset"]["version"], "2.0", "glTF asset version");
            let buffer_uri = json["buffers"][0]["uri"]
                .as_str()
                .expect("external buffer URI");
            assert!(
                path.parent()
                    .expect("artifact has a parent directory")
                    .join(buffer_uri)
                    .is_file(),
                "the glTF buffer {buffer_uri} sits beside the artifact"
            );
        }
        OutputFormat::Blend => assert!(
            bytes.starts_with(b"BLENDER")
                || bytes.starts_with(b"\x28\xb5\x2f\xfd")
                || bytes.starts_with(b"\x1f\x8b"),
            "unrecognized .blend or compressed container signature"
        ),
        OutputFormat::Obj => {
            let text = str::from_utf8(&bytes).expect("OBJ text");
            assert!(
                text.lines().any(|line| line.starts_with("v ")),
                "OBJ has vertices"
            );
            assert!(
                text.lines().any(|line| line.starts_with("f ")),
                "OBJ has faces"
            );
            assert!(
                text.lines().any(|line| line.starts_with("mtllib ")),
                "OBJ names a material library"
            );
            let mtl = text
                .lines()
                .find_map(|line| line.strip_prefix("mtllib "))
                .expect("OBJ declares its material library");
            assert!(
                path.parent()
                    .expect("artifact has a parent directory")
                    .join(mtl)
                    .is_file(),
                "the material library {mtl} sits beside the OBJ"
            );
        }
        OutputFormat::Ply => assert!(bytes.starts_with(b"ply\n"), "PLY magic"),
        OutputFormat::Stl => {
            assert!(bytes.len() >= 84, "binary STL header and triangle count");
            let triangles = u32::from_le_bytes(
                bytes[80..84]
                    .try_into()
                    .expect("binary STL triangle count has four bytes"),
            );
            assert!(triangles >= 24, "unexpected STL triangle count {triangles}");
        }
        OutputFormat::Abc => assert!(bytes.starts_with(b"Ogawa"), "Alembic Ogawa magic"),
        OutputFormat::Fbx => assert!(
            bytes.starts_with(b"Kaydara FBX Binary")
                || str::from_utf8(&bytes).is_ok_and(|text| text.starts_with("; FBX")),
            "unrecognized FBX signature"
        ),
        OutputFormat::Usd => assert!(
            bytes.starts_with(b"PXR-USDC") || bytes.starts_with(b"#usda"),
            "USD crate or text signature"
        ),
        OutputFormat::Usda => assert!(bytes.starts_with(b"#usda"), "USD text signature"),
        OutputFormat::Usdc => assert!(bytes.starts_with(b"PXR-USDC"), "USD crate signature"),
        OutputFormat::Usdz => assert!(bytes.starts_with(b"PK\x03\x04"), "USDZ ZIP signature"),
        OutputFormat::Sdf => {
            let text = str::from_utf8(&bytes).expect("SDF XML");
            assert!(text.contains("<sdf"), "SDF root element");
            assert!(
                path.parent()
                    .expect("artifact has a parent directory")
                    .join("meshes/model.glb")
                    .is_file(),
                "the SDF bundle carries meshes/model.glb"
            );
        }
        _ => panic!("cannot verify signature for unsupported Blender output format {format:?}"),
    }
}

fn assert_pbr_materials(recipe: &AssetRecipe) {
    use blr::BlenderSession;
    use blr::pyo3::prelude::*;

    Python::attach(BlenderSession::from_attached)
        .expect("attach Blender for material inspection")
        .with_python(|access| {
            let py = access.raw_python();
            let bpy = py.import("bpy")?;
            let objects = bpy
                .getattr("context")?
                .getattr("scene")?
                .getattr("objects")?;
            for spec in &recipe.objects {
                let object = objects.get_item(spec.name.as_str())?;
                let material = object.getattr("active_material")?;
                assert!(
                    !material.is_none(),
                    "{} has no assigned material",
                    spec.name
                );
                let node = material
                    .getattr("node_tree")?
                    .getattr("nodes")?
                    .get_item("Principled BSDF")?;
                let inputs = node.getattr("inputs")?;
                let material_name = spec
                    .material
                    .as_ref()
                    .expect("fixture object has a material");
                let expected = recipe
                    .materials
                    .get(material_name)
                    .expect("fixture material exists");
                let color: [f32; 4] = inputs
                    .get_item("Base Color")?
                    .getattr("default_value")?
                    .extract()?;
                for (actual, expected) in color.into_iter().zip(expected.base_color) {
                    assert!(
                        (f64::from(actual) - expected).abs() < 1e-5,
                        "{} base color differs: actual={actual}, expected={expected}",
                        spec.name
                    );
                }
                let metallic: f32 = inputs
                    .get_item("Metallic")?
                    .getattr("default_value")?
                    .extract()?;
                let roughness: f32 = inputs
                    .get_item("Roughness")?
                    .getattr("default_value")?
                    .extract()?;
                assert!(
                    (f64::from(metallic) - expected.metallic).abs() < 1e-5,
                    "{} metallic differs: actual={metallic}, expected={}",
                    spec.name,
                    expected.metallic
                );
                assert!(
                    (f64::from(roughness) - expected.roughness).abs() < 1e-5,
                    "{} roughness differs: actual={roughness}, expected={}",
                    spec.name,
                    expected.roughness
                );
            }
            Ok(())
        })
        .expect("inspect Blender PBR materials");
}

fn reopen_blend_and_assert_scene(path: &Path, recipe: &AssetRecipe) {
    use blr::pyo3::prelude::*;
    use blr::{BlendProject, BlenderSession};

    let session = Python::attach(BlenderSession::from_attached)
        .expect("attach Blender for saved project inspection");
    let _project = BlendProject::open(&session, path).expect("reopen saved Blender project");
    session
        .with_python(|access| {
            let py = access.raw_python();
            let bpy = py.import("bpy")?;
            let objects = bpy
                .getattr("context")?
                .getattr("scene")?
                .getattr("objects")?;
            let depsgraph = bpy
                .getattr("context")?
                .call_method0("evaluated_depsgraph_get")?;
            for spec in &recipe.objects {
                let object = objects.get_item(spec.name.as_str())?;
                assert_eq!(
                    object.getattr("type")?.extract::<String>()?,
                    "MESH",
                    "{} is a mesh object",
                    spec.name
                );
                let evaluated = object.call_method1("evaluated_get", (&depsgraph,))?;
                let mesh = evaluated.call_method0("to_mesh")?;
                assert_eq!(mesh.getattr("vertices")?.len()?, 8, "a cube has 8 vertices");
                assert_eq!(mesh.getattr("polygons")?.len()?, 6, "a cube has 6 faces");
                evaluated.call_method0("to_mesh_clear")?;

                let material = object.getattr("active_material")?;
                assert!(
                    !material.is_none(),
                    "saved object {} has no material",
                    spec.name
                );
                let node = material
                    .getattr("node_tree")?
                    .getattr("nodes")?
                    .get_item("Principled BSDF")?;
                let inputs = node.getattr("inputs")?;
                let material_name = spec
                    .material
                    .as_ref()
                    .expect("fixture object has a material");
                let expected = recipe
                    .materials
                    .get(material_name)
                    .expect("fixture material exists");
                let color: [f32; 4] = inputs
                    .get_item("Base Color")?
                    .getattr("default_value")?
                    .extract()?;
                for (actual, expected) in color.into_iter().zip(expected.base_color) {
                    assert!(
                        (f64::from(actual) - expected).abs() < 1e-5,
                        "saved {} base color differs: actual={actual}, expected={expected}",
                        spec.name
                    );
                }
                let metallic: f32 = inputs
                    .get_item("Metallic")?
                    .getattr("default_value")?
                    .extract()?;
                let roughness: f32 = inputs
                    .get_item("Roughness")?
                    .getattr("default_value")?
                    .extract()?;
                assert!(
                    (f64::from(metallic) - expected.metallic).abs() < 1e-5,
                    "saved {} metallic differs: actual={metallic}, expected={}",
                    spec.name,
                    expected.metallic
                );
                assert!(
                    (f64::from(roughness) - expected.roughness).abs() < 1e-5,
                    "saved {} roughness differs: actual={roughness}, expected={}",
                    spec.name,
                    expected.roughness
                );
            }
            Ok(())
        })
        .expect("inspect reopened Blender project scene");
}

#[test]
#[ignore = "requires the pinned Blender 5.2.2 and CPython 3.13 runtime"]
fn live_portable_exports_have_real_signatures_geometry_and_materials() {
    let generator = BlenderGenerator::try_new().expect("initialize Blender runtime");
    let recipe = fixture();
    let root = tempfile::tempdir().expect("output root");

    for format in [OutputFormat::Glb, OutputFormat::Gltf, OutputFormat::Blend] {
        let output_dir = root.path().join(format!("{format:?}"));
        fs::create_dir(&output_dir).expect("create portable export directory");
        let output = generate(&generator, &recipe, &output_dir, &[format]);
        assert_fixture_metrics(&output);
        let path = output_dir.join(artifact(&output, format));
        assert_signature(&path, format);
        assert_pbr_materials(&recipe);
        if format == OutputFormat::Blend {
            reopen_blend_and_assert_scene(&path, &recipe);
        }
    }
}

#[test]
#[ignore = "requires the pinned Blender 5.2.2 and CPython 3.13 runtime"]
fn live_all_formats_export_in_one_request() {
    let generator = BlenderGenerator::try_new().expect("initialize Blender runtime");
    let recipe = fixture();
    let root = tempfile::tempdir().expect("output root");
    let formats = [
        OutputFormat::Glb,
        OutputFormat::Gltf,
        OutputFormat::Blend,
        OutputFormat::Obj,
        OutputFormat::Ply,
        OutputFormat::Stl,
        OutputFormat::Abc,
        OutputFormat::Fbx,
        OutputFormat::Usd,
        OutputFormat::Usda,
        OutputFormat::Usdc,
        OutputFormat::Usdz,
        OutputFormat::Sdf,
    ];
    let output = generate(&generator, &recipe, root.path(), &formats);
    assert_fixture_metrics(&output);
    for format in formats {
        assert_signature(&root.path().join(artifact(&output, format)), format);
    }
    assert_pbr_materials(&recipe);
}

#[test]
#[ignore = "requires the pinned Blender 5.2.2 and CPython 3.13 runtime"]
fn live_exports_name_meshes_after_objects_restore_the_scene_and_stamp_usdz_entries() {
    use blr::BlenderSession;
    use blr::pyo3::prelude::*;

    let generator = BlenderGenerator::try_new().expect("initialize Blender runtime");
    let recipe = fixture();
    let root = tempfile::tempdir().expect("output root");
    let formats = [
        OutputFormat::Glb,
        OutputFormat::Usda,
        OutputFormat::Usdz,
        OutputFormat::Blend,
    ];
    let expected: BTreeSet<String> = recipe
        .objects
        .iter()
        .map(|object| format!("{}_mesh", object.name))
        .collect();
    for run in ["first", "second"] {
        let output_dir = root.path().join(run);
        fs::create_dir(&output_dir).expect("create output directory");
        let output = generate(&generator, &recipe, &output_dir, &formats);
        assert_fixture_metrics(&output);

        let glb = fs::read(output_dir.join(artifact(&output, OutputFormat::Glb))).expect("GLB");
        let json_length = u32::from_le_bytes(glb[12..16].try_into().expect("chunk length"));
        let document: serde_json::Value =
            serde_json::from_slice(&glb[20..20 + json_length as usize]).expect("GLB JSON");
        let meshes = document["meshes"].as_array().expect("GLB meshes");
        let names: BTreeSet<String> = meshes
            .iter()
            .map(|mesh| mesh["name"].as_str().expect("named mesh").to_owned())
            .collect();
        assert_eq!(names, expected, "GLB mesh names");

        let usda = fs::read_to_string(output_dir.join(artifact(&output, OutputFormat::Usda)))
            .expect("USDA text");
        for name in &expected {
            assert!(
                usda.contains(&format!("def Mesh \"{name}\"")),
                "USDA lacks mesh prim {name}:\n{usda}"
            );
        }
        // Blender's USD exporter orders sibling prims differently between runs (observed with
        // 5.2.2), so repeated archives of this two-object asset need not be byte-identical; the
        // entry timestamps, the only clock bytes, must still be the ZIP epoch.
        let archive =
            fs::read(output_dir.join(artifact(&output, OutputFormat::Usdz))).expect("USDZ");
        let stamps = usdz_entry_stamps(&archive);
        assert!(!stamps.is_empty(), "USDZ has entries");
        assert!(
            stamps
                .iter()
                .all(|stamp| *stamp == ([0, 0, 0x21, 0], [0, 0, 0x21, 0])),
            "USDZ entries keep exporter timestamps: {stamps:?}"
        );

        // Exports run on temporary realized meshes; the generated scene must be restored.
        let session = Python::attach(BlenderSession::from_attached).expect("attach Blender");
        session
            .with_python(|access| {
                let bpy = access.raw_python().import("bpy")?;
                let data = bpy.getattr("data")?;
                for name in &expected {
                    assert!(
                        data.getattr("meshes")?
                            .call_method1("get", (name,))?
                            .is_none()
                    );
                }
                for spec in &recipe.objects {
                    let object = data.getattr("objects")?.get_item(spec.name.as_str())?;
                    let modifiers = object.getattr("modifiers")?;
                    assert!(modifiers.len()? > 0, "{} lost its modifiers", spec.name);
                    for modifier in modifiers.try_iter()? {
                        let modifier = modifier?;
                        assert!(modifier.getattr("show_viewport")?.extract::<bool>()?);
                        assert!(modifier.getattr("show_render")?.extract::<bool>()?);
                    }
                }
                Ok(())
            })
            .expect("inspect restored scene");
        reopen_blend_and_assert_scene(
            &output_dir.join(artifact(&output, OutputFormat::Blend)),
            &recipe,
        );
    }
}

/// Returns each USDZ entry's MS-DOS time and date fields from its central and its local header.
fn usdz_entry_stamps(archive: &[u8]) -> Vec<([u8; 4], [u8; 4])> {
    let u16_at = |at: usize| usize::from(u16::from_le_bytes([archive[at], archive[at + 1]]));
    let u32_at = |at: usize| {
        usize::try_from(u32::from_le_bytes(
            archive[at..at + 4].try_into().expect("four bytes"),
        ))
        .expect("offset fits usize")
    };
    let end = archive.len() - 22;
    assert_eq!(
        &archive[end..end + 4],
        b"PK\x05\x06",
        "USDZ ends in its directory record"
    );
    let mut entry = u32_at(end + 16);
    let mut stamps = Vec::new();
    for _ in 0..u16_at(end + 10) {
        assert_eq!(&archive[entry..entry + 4], b"PK\x01\x02", "central header");
        let local = u32_at(entry + 42);
        assert_eq!(&archive[local..local + 4], b"PK\x03\x04", "local header");
        stamps.push((
            archive[entry + 12..entry + 16]
                .try_into()
                .expect("central stamp"),
            archive[local + 10..local + 14]
                .try_into()
                .expect("local stamp"),
        ));
        entry += 46 + u16_at(entry + 28) + u16_at(entry + 30) + u16_at(entry + 32);
    }
    stamps
}

#[test]
#[ignore = "requires the pinned Blender 5.2.2 and CPython 3.13 runtime"]
fn live_legacy_exports_have_real_signatures_and_companions() {
    let generator = BlenderGenerator::try_new().expect("initialize Blender runtime");
    let recipe = fixture();
    let root = tempfile::tempdir().expect("output root");

    for format in [
        OutputFormat::Obj,
        OutputFormat::Ply,
        OutputFormat::Stl,
        OutputFormat::Abc,
        OutputFormat::Fbx,
    ] {
        let output_dir = root.path().join(format!("{format:?}"));
        fs::create_dir(&output_dir).expect("create legacy export directory");
        let output = generate(&generator, &recipe, &output_dir, &[format]);
        assert_fixture_metrics(&output);
        assert_signature(&output_dir.join(artifact(&output, format)), format);
    }
}

#[test]
#[ignore = "requires the pinned Blender 5.2.2 and CPython 3.13 runtime"]
fn live_usd_exports_have_real_signatures() {
    let generator = BlenderGenerator::try_new().expect("initialize Blender runtime");
    let recipe = fixture();
    let root = tempfile::tempdir().expect("output root");

    for format in [
        OutputFormat::Usd,
        OutputFormat::Usda,
        OutputFormat::Usdc,
        OutputFormat::Usdz,
    ] {
        let output_dir = root.path().join(format!("{format:?}"));
        fs::create_dir(&output_dir).expect("create USD export directory");
        let output = generate(&generator, &recipe, &output_dir, &[format]);
        assert_fixture_metrics(&output);
        assert_signature(&output_dir.join(artifact(&output, format)), format);
    }
}

#[test]
#[ignore = "requires the pinned Blender 5.2.2 and CPython 3.13 runtime"]
fn live_sdf_export_has_model_mesh_and_reimported_interchange_geometry() {
    let generator = BlenderGenerator::try_new().expect("initialize Blender runtime");
    let recipe = fixture();
    let root = tempfile::tempdir().expect("output root");
    let sdf_dir = root.path().join("sdf");
    fs::create_dir(&sdf_dir).expect("create SDF export directory");
    let output = generate(&generator, &recipe, &sdf_dir, &[OutputFormat::Sdf]);
    assert_fixture_metrics(&output);
    assert_signature(
        &sdf_dir.join(artifact(&output, OutputFormat::Sdf)),
        OutputFormat::Sdf,
    );

    // Direct backend calls exercise Blender importers but do not exercise engine
    // input identity, closure discovery, or cache publication.
    for format in [
        OutputFormat::Glb,
        OutputFormat::Gltf,
        OutputFormat::Obj,
        OutputFormat::Ply,
        OutputFormat::Stl,
        OutputFormat::Abc,
        OutputFormat::Fbx,
        OutputFormat::Usd,
        OutputFormat::Usda,
        OutputFormat::Usdc,
        OutputFormat::Usdz,
    ] {
        let export_dir = root.path().join(format!("roundtrip_{format:?}"));
        fs::create_dir(&export_dir).expect("create roundtrip export directory");
        let exported = generate(&generator, &recipe, &export_dir, &[format]);
        let path = export_dir.join(artifact(&exported, format));
        let mut imported_recipe = AssetRecipe::cube(format!("roundtrip_{format:?}"), [1.0; 3]);
        imported_recipe.generator = "blender".into();
        imported_recipe.objects[0].geometry = GeometrySource::Import { path };
        let import_dir = root.path().join(format!("import_{format:?}"));
        fs::create_dir(&import_dir).expect("create roundtrip import directory");
        let imported = generate(
            &generator,
            &imported_recipe,
            &import_dir,
            &[OutputFormat::Glb],
        );
        assert_reimported_fixture_metrics(&imported, format);
    }
}
