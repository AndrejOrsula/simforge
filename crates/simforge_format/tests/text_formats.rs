//! Text formats (OBJ, MTL, PLY, SDF metadata): exact output for small scenes.

use std::fs;
use std::path::{Path, PathBuf};

use simforge_core::{Material, Mesh, MeshObject, OutputFormat, Scene};
use simforge_format::{ExportOptions, encode_glb, export_scene, export_scene_with_options};

fn triangle() -> Mesh {
    Mesh::new(
        vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        vec![[0, 1, 2]],
    )
}

fn scene_with_mesh(mesh: Mesh, name: &str) -> Scene {
    Scene {
        objects: vec![MeshObject::new(name, mesh)],
    }
}

fn artifact_path(directory: &Path, artifact: &str) -> PathBuf {
    directory.join(artifact)
}

#[test]
fn obj_keeps_one_based_face_indices_attributes_and_sanitized_name() {
    let mut mesh = triangle();
    mesh.normals = vec![[0.25, 0.5, 0.75]; 3];
    mesh.uvs = vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
    let scene = scene_with_mesh(mesh, "part.β-name");
    let directory = tempfile::tempdir().expect("temporary export directory should be created");
    let artifacts = export_scene(&scene, OutputFormat::Obj, directory.path(), "asset")
        .expect("OBJ export should succeed");
    assert_eq!(artifacts.len(), 2, "OBJ declares its MTL sidecar");
    assert_eq!(
        artifacts[0].path,
        Path::new("asset.obj"),
        "OBJ path is relative"
    );
    assert_eq!(
        artifacts[1].path,
        Path::new("asset.mtl"),
        "MTL path is relative"
    );
    let text = fs::read_to_string(artifact_path(directory.path(), "asset.obj"))
        .expect("OBJ output should be readable as text");
    assert!(
        text.starts_with("mtllib asset.mtl\n\no "),
        "OBJ output starts with its first object record and no unwritten buffer bytes"
    );
    assert!(
        text.contains("o part__-name\n"),
        "unsupported object-name characters become underscores"
    );
    assert!(
        text.contains("f 1/1/1 2/2/2 3/3/3\n"),
        "OBJ indices start at one and reference UVs and normals"
    );
    assert!(
        text.contains("vn 0.25 0.5 0.75\n"),
        "OBJ normals preserve their XYZ components in order"
    );
    assert!(
        text.contains("vt 0 0\n"),
        "OBJ writes supplied UV coordinates"
    );
}

#[test]
fn obj_advances_attribute_offsets_between_objects() {
    let mut first = triangle();
    first.normals = vec![[0.0, 0.0, 1.0]; 3];
    first.uvs = vec![[0.0, 0.0]; 3];
    let mut second = triangle();
    second.normals = vec![[0.0, 1.0, 0.0]; 3];
    second.uvs = vec![[0.5, 0.5]; 3];
    let scene = Scene {
        objects: vec![
            MeshObject::new("first", first),
            MeshObject::new("second", second),
        ],
    };
    let directory = tempfile::tempdir().expect("temporary export directory should be created");
    export_scene(&scene, OutputFormat::Obj, directory.path(), "parts")
        .expect("two-object OBJ export should succeed");
    let text = fs::read_to_string(artifact_path(directory.path(), "parts.obj"))
        .expect("OBJ output should be readable as text");
    assert!(
        text.contains("f 4/4/4 5/5/5 6/6/6\n"),
        "the second object starts after the first object's positions, UVs, and normals"
    );
}

#[test]
fn obj_long_name_survives_buffer_flushes() {
    let name = "a".repeat(9_000);
    let scene = scene_with_mesh(triangle(), &name);
    let directory = tempfile::tempdir().expect("temporary export directory should be created");
    export_scene(&scene, OutputFormat::Obj, directory.path(), "long")
        .expect("long-name OBJ export should succeed");
    let text = fs::read_to_string(artifact_path(directory.path(), "long.obj"))
        .expect("OBJ output should remain UTF-8 after buffer flushes");
    assert!(
        text.contains(&format!("\no {name}\n")),
        "buffer flushes preserve every object-name byte"
    );
}

#[test]
fn obj_flushes_a_single_final_buffer_byte() {
    let directory = tempfile::tempdir().expect("temporary export directory should be created");
    let initial = scene_with_mesh(triangle(), "x");
    export_scene(&initial, OutputFormat::Obj, directory.path(), "first")
        .expect("initial OBJ export should succeed");
    let initial_length = usize::try_from(
        fs::metadata(artifact_path(directory.path(), "first.obj"))
            .expect("initial OBJ should exist")
            .len(),
    )
    .expect("small OBJ length should fit usize");
    let extra_name_bytes = (1 + 8_192 - initial_length % 8_192) % 8_192;
    let name_length = 1 + if extra_name_bytes == 0 {
        8_192
    } else {
        extra_name_bytes
    };
    let name = "b".repeat(name_length);
    let final_scene = scene_with_mesh(triangle(), &name);
    export_scene(&final_scene, OutputFormat::Obj, directory.path(), "final")
        .expect("OBJ export with one buffered final byte should succeed");
    let bytes = fs::read(artifact_path(directory.path(), "final.obj"))
        .expect("final OBJ should be readable");
    assert_eq!(
        bytes.last(),
        Some(&b'\n'),
        "finish flushes the final newline when exactly one byte remains buffered"
    );
}

#[test]
fn obj_flushes_when_the_buffer_is_exactly_full() {
    let directory = tempfile::tempdir().expect("temporary export directory should be created");
    let prefix_length = "mtllib exact.mtl\n\no ".len();
    let name = "b".repeat(8_192 - prefix_length);
    let scene = scene_with_mesh(triangle(), &name);
    export_scene(&scene, OutputFormat::Obj, directory.path(), "exact")
        .expect("OBJ export ending at a full buffer boundary should succeed");
    let bytes = fs::read(artifact_path(directory.path(), "exact.obj"))
        .expect("exact-boundary OBJ should be readable");
    assert!(
        bytes.len() > 8_192,
        "fixture crosses a full buffer boundary"
    );
    assert_eq!(
        bytes.last(),
        Some(&b'\n'),
        "the final object record survives the exact buffer boundary"
    );
}

#[test]
fn obj_rejects_invalid_stems_before_creating_output() {
    let scene = scene_with_mesh(triangle(), "part");
    for stem in ["", ".", "..", "two/parts", "β"] {
        let directory = tempfile::tempdir().expect("temporary parent directory should be created");
        let output = directory.path().join("not-created");
        let result = export_scene(&scene, OutputFormat::Obj, &output, stem);
        assert!(result.is_err(), "invalid stem {stem:?} must fail");
        assert!(
            !output.exists(),
            "invalid stem {stem:?} must fail before creating output"
        );
    }
}

#[test]
fn ply_export_accepts_exact_aggregate_byte_budget() {
    let scene = scene_with_mesh(triangle(), "triangle");
    let directory = tempfile::tempdir().expect("temporary export directory should be created");
    export_scene(&scene, OutputFormat::Ply, directory.path(), "mesh")
        .expect("unbounded PLY export should succeed");
    let length = fs::metadata(artifact_path(directory.path(), "mesh.ply"))
        .expect("PLY output should exist")
        .len();
    let exact = ExportOptions {
        max_bytes: length,
        ..ExportOptions::default()
    };
    let result =
        export_scene_with_options(&scene, OutputFormat::Ply, directory.path(), "exact", &exact);
    assert!(
        result.is_ok(),
        "the byte budget accepts output whose size equals the limit"
    );
}

#[test]
fn in_memory_glb_accepts_exact_byte_budget() {
    let scene = scene_with_mesh(triangle(), "triangle");
    let unbounded = encode_glb(&scene, &ExportOptions::default())
        .expect("unbounded in-memory GLB encoding should succeed");
    let exact = ExportOptions {
        max_bytes: unbounded.len() as u64,
        ..ExportOptions::default()
    };
    let bounded = encode_glb(&scene, &exact)
        .expect("in-memory GLB should fit a byte budget equal to its encoded length");
    assert_eq!(
        bounded, unbounded,
        "exact-budget encoding preserves the full GLB bytes"
    );
}

#[test]
fn stl_writes_expected_binary_triangle_record() {
    let mut mesh = triangle();
    mesh.triangles = vec![[0, 1, 2]; 500];
    let scene = scene_with_mesh(mesh, "triangle");
    let directory = tempfile::tempdir().expect("temporary export directory should be created");
    export_scene(&scene, OutputFormat::Stl, directory.path(), "face")
        .expect("STL export should succeed");
    let bytes = fs::read(artifact_path(directory.path(), "face.stl"))
        .expect("STL output should be readable");
    assert_eq!(
        bytes.len(),
        25_084,
        "binary STL contains an 80-byte header, count, and 500 50-byte triangles"
    );
    assert_eq!(
        &bytes[80..84],
        &500_u32.to_le_bytes(),
        "STL triangle count is little-endian"
    );
    assert_eq!(
        &bytes[84..96],
        &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 63],
        "STL face normal is the positive Z unit vector"
    );
}

#[test]
fn ply_writes_long_coordinate_rows_across_buffer_flushes() {
    let mut mesh = triangle();
    mesh.positions
        .extend(vec![[123.456, 123.456, 123.456]; 1_000]);
    let scene = scene_with_mesh(mesh, "many-points");
    let directory = tempfile::tempdir().expect("temporary export directory should be created");
    export_scene(&scene, OutputFormat::Ply, directory.path(), "points")
        .expect("PLY export with long coordinate rows should succeed");
    let text = fs::read_to_string(artifact_path(directory.path(), "points.ply"))
        .expect("PLY output should remain readable as text after buffer flushes");
    assert_eq!(
        text.matches("123.456 123.456 123.456\n").count(),
        1_000,
        "every long coordinate row survives bounded text writes"
    );
}

#[test]
fn obj_material_sidecar_preserves_color_opacity_and_roughness_mapping() {
    let mut object = MeshObject::new("surface", triangle());
    object.material = Some(Material {
        base_color: [0.25, 0.5, 0.75, 0.4],
        metallic: 0.9,
        roughness: 0.2,
    });
    let scene = Scene {
        objects: vec![object],
    };
    let directory = tempfile::tempdir().expect("temporary export directory should be created");
    export_scene(&scene, OutputFormat::Obj, directory.path(), "mat")
        .expect("material OBJ export should succeed");
    let text = fs::read_to_string(artifact_path(directory.path(), "mat.mtl"))
        .expect("MTL output should be readable as text");
    assert!(
        text.contains("Kd 0.25 0.5 0.75\nd 0.4\nNs 800\n"),
        "MTL maps base color, opacity, and roughness to shininess"
    );
}
