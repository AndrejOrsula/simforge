//! Public format regression checks for binary STL, GLB, and SDF metadata.

use std::fs;
use std::path::Path;

use serde_json::Value;
use simforge_core::{CancellationToken, Material, Mesh, MeshObject, OutputFormat, Scene};
use simforge_format::{ExportOptions, encode_glb, export_scene, write_sdf_metadata};
use tempfile::TempDir;

fn scene_with_objects() -> Scene {
    let mesh = Mesh::new(
        vec![[1.0, 2.0, 3.0], [4.0, 7.0, 5.0], [2.0, 4.0, 11.0]],
        vec![[0, 1, 2]],
    );
    let mut first = MeshObject::new("first", mesh.clone());
    first.material = Some(Material {
        base_color: [0.2, 0.4, 0.6, 1.0],
        metallic: 0.25,
        roughness: 0.75,
    });
    let second = MeshObject::new("second", mesh);
    Scene {
        objects: vec![first, second],
    }
}

fn temp() -> TempDir {
    tempfile::tempdir().expect("test directory can be created")
}

fn json_chunk(bytes: &[u8]) -> Value {
    assert_eq!(&bytes[..4], b"glTF", "GLB must start with its magic");
    let json_length = u32::from_le_bytes(
        bytes[12..16]
            .try_into()
            .expect("GLB JSON length is four bytes"),
    ) as usize;
    assert_eq!(
        u32::from_le_bytes(bytes[16..20].try_into().expect("GLB type is four bytes")),
        0x4e4f_534a,
        "first GLB chunk must be JSON"
    );
    serde_json::from_slice(&bytes[20..20 + json_length]).expect("GLB JSON chunk is valid")
}

#[test]
#[allow(clippy::cast_possible_truncation)] // Expected normals are compared in STL's f32 wire representation.
fn binary_stl_reports_hand_derived_face_normal() {
    let dir = temp();
    let mut scene = scene_with_objects();
    scene.objects[1].mesh.positions = vec![[0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [2.0, 2.0, 2.0]];
    export_scene(&scene, OutputFormat::Stl, dir.path(), "shape")
        .expect("binary STL export succeeds");
    let bytes = fs::read(dir.path().join("shape.stl")).expect("binary STL can be read");
    assert_eq!(
        bytes.len(),
        184,
        "two triangles use 50 bytes each plus the header"
    );
    assert_eq!(
        u32::from_le_bytes(bytes[80..84].try_into().expect("STL count is four bytes")),
        2,
        "STL triangle count must include both objects"
    );
    let normal = [
        f32::from_le_bytes(
            bytes[84..88]
                .try_into()
                .expect("normal component is four bytes"),
        ),
        f32::from_le_bytes(
            bytes[88..92]
                .try_into()
                .expect("normal component is four bytes"),
        ),
        f32::from_le_bytes(
            bytes[92..96]
                .try_into()
                .expect("normal component is four bytes"),
        ),
    ];
    let length = 1781.0_f64.sqrt();
    let expected = [
        (36.0 / length) as f32,
        (-22.0 / length) as f32,
        (1.0 / length) as f32,
    ];
    assert_eq!(
        normal, expected,
        "STL normal must be normalized cross product (36,-22,1)"
    );
    assert_eq!(
        &bytes[96..132],
        &[
            0x00, 0x00, 0x80, 0x3f, 0x00, 0x00, 0x00, 0x40, 0x00, 0x00, 0x40, 0x40, 0x00, 0x00,
            0x80, 0x40, 0x00, 0x00, 0xe0, 0x40, 0x00, 0x00, 0xa0, 0x40, 0x00, 0x00, 0x00, 0x40,
            0x00, 0x00, 0x80, 0x40, 0x00, 0x00, 0x30, 0x41,
        ],
        "STL must encode original triangle positions as little-endian f32"
    );
    assert_eq!(
        &bytes[134..146],
        &[0; 12],
        "degenerate STL triangle must use the documented zero normal"
    );
}

#[test]
fn glb_preserves_object_references_index_count_material_flags_and_padding() {
    let scene = scene_with_objects();
    let encoded = encode_glb(&scene, &ExportOptions::default()).expect("GLB encodes in memory");
    let json = json_chunk(&encoded);
    let json_length = u32::from_le_bytes(
        encoded[12..16]
            .try_into()
            .expect("GLB JSON length is four bytes"),
    ) as usize;
    assert_eq!(
        json_length % 4,
        0,
        "GLB JSON chunk must have four-byte padding"
    );
    assert_eq!(
        json["nodes"][0]["mesh"], 0,
        "first node must reference first mesh"
    );
    assert_eq!(
        json["nodes"][1]["mesh"], 1,
        "second node must reference second mesh"
    );
    assert_eq!(
        json["scenes"][0]["nodes"],
        serde_json::json!([0, 1]),
        "scene must select both node indices"
    );
    assert_eq!(
        json["accessors"][1]["count"], 3,
        "one triangle has three indices"
    );
    assert_eq!(
        json["materials"][0]["doubleSided"], false,
        "exported materials must keep the documented single-sided default"
    );
    assert!(
        json["materials"][0].get("alphaMode").is_none(),
        "fully opaque material must omit alphaMode"
    );
    assert!(
        json["buffers"][0].get("uri").is_none(),
        "binary GLB buffer must not have an external URI"
    );

    let dir = temp();
    export_scene(&scene, OutputFormat::Gltf, dir.path(), "shape")
        .expect("JSON glTF export succeeds");
    let document: Value = serde_json::from_slice(
        &fs::read(dir.path().join("shape.gltf")).expect("glTF JSON can be read"),
    )
    .expect("glTF JSON parses");
    assert_eq!(
        document["buffers"][0]["uri"], "shape.bin",
        "JSON glTF names its sidecar"
    );
    assert!(
        Path::new(&dir.path().join("shape.bin")).is_file(),
        "named buffer sidecar exists"
    );
}

#[test]
fn sdf_metadata_accepts_exact_budget_and_writes_exact_references() {
    let dir = temp();
    fs::create_dir(dir.path().join("meshes")).expect("mesh directory can be created");
    fs::write(dir.path().join("meshes/mesh.glb"), b"glb").expect("mesh fixture can be written");
    let expected_sdf = "<?xml version=\"1.0\"?>\n<sdf version=\"1.9\"><model name=\"model\">\n    <link name=\"model\"><visual name=\"visual\"><geometry><mesh><uri>meshes/mesh.glb</uri></mesh></geometry></visual><collision name=\"collision\"><geometry><mesh><uri>meshes/mesh.glb</uri></mesh></geometry></collision></link>\n    <static>true</static>\n</model></sdf>\n";
    let expected_config = "<?xml version=\"1.0\"?>\n<model><name>model</name><version>1.0</version><sdf version=\"1.9\">model.sdf</sdf><author><name>SimForge</name></author><description>Generated SimForge model</description></model>\n";
    let options = ExportOptions {
        max_bytes: (expected_sdf.len() + expected_config.len()) as u64,
        cancellation: CancellationToken::new(),
    };
    let artifacts = write_sdf_metadata(dir.path(), "model", "meshes/mesh.glb", &options)
        .expect("metadata must accept a byte budget equal to its exact output length");
    assert_eq!(
        artifacts.len(),
        2,
        "metadata export returns its two XML artifacts"
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("model.sdf")).expect("SDF metadata can be read"),
        expected_sdf,
        "SDF metadata must preserve the exact model and relative mesh URI"
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("model.config")).expect("model config can be read"),
        expected_config,
        "model config must preserve the exact model metadata"
    );
}

#[test]
fn sdf_metadata_rejects_invalid_uri_spellings() {
    let dir = temp();
    fs::write(dir.path().join("mesh.glb"), b"glb").expect("mesh fixture can be written");
    for mesh_uri in ["", "/mesh.glb", "mesh.glb/", "/", "/meshes/"] {
        let error = write_sdf_metadata(dir.path(), "model", mesh_uri, &ExportOptions::default())
            .expect_err("a URI that is empty or starts or ends with a slash is rejected");
        assert_eq!(
            error.to_string(),
            "invalid recipe: SDF mesh URI must be a nonempty relative path",
            "{mesh_uri:?} is reported as not being a relative path"
        );
    }
    assert!(
        write_sdf_metadata(
            dir.path(),
            "model",
            "meshes//mesh.glb",
            &ExportOptions::default()
        )
        .is_err(),
        "an empty path component is rejected"
    );
}

#[test]
fn sdf_metadata_rejects_control_characters_in_names_and_uris() {
    let dir = temp();
    fs::write(dir.path().join("mesh.glb"), b"glb").expect("mesh fixture can be written");
    for (model_name, mesh_uri) in [("bad\u{1}", "mesh.glb"), ("model", "mesh\u{1}.glb")] {
        assert!(
            write_sdf_metadata(dir.path(), model_name, mesh_uri, &ExportOptions::default())
                .is_err(),
            "control characters must be rejected before SDF XML is written"
        );
    }
}

#[test]
fn glb_byte_limit_counts_json_padding() {
    // Four consecutive name lengths give every JSON length modulo four, so at least
    // three of the files need padding bytes after their JSON chunk.
    for name in ["a", "ab", "abc", "abcd"] {
        let scene = Scene {
            objects: vec![MeshObject::new(
                name,
                Mesh::new(
                    vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
                    vec![[0, 1, 2]],
                ),
            )],
        };
        let exact = temp();
        let artifacts = export_scene(&scene, OutputFormat::Glb, exact.path(), "part")
            .expect("unlimited GLB export succeeds");
        let length = fs::metadata(exact.path().join(&artifacts[0].path))
            .expect("GLB exists")
            .len();
        for (max_bytes, fits) in [(length, true), (length - 1, false)] {
            let directory = temp();
            let result = simforge_format::export_scene_with_options(
                &scene,
                OutputFormat::Glb,
                directory.path(),
                "part",
                &ExportOptions {
                    max_bytes,
                    cancellation: CancellationToken::new(),
                },
            );
            assert_eq!(
                result.is_ok(),
                fits,
                "object {name:?}: a {length}-byte GLB under a {max_bytes}-byte limit"
            );
        }
    }
}
