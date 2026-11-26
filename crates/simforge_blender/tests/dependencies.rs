//! Live import dependency closure in the pinned Blender runtime (ignored elsewhere).

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use simforge_blender::BlenderGenerator;
use simforge_core::{AssetRecipe, Generator, GeometrySource};

#[test]
#[ignore = "requires the pinned Blender 5.3.0 and CPython 3.13 runtime"]
fn obj_closure_includes_source_and_material_library() {
    let dir = tempfile::tempdir().expect("temporary directory");
    let obj = dir.path().join("mesh.obj");
    let mtl = dir.path().join("material.mtl");
    let texture = dir.path().join("albedo.ppm");
    let normal = dir.path().join("textures/normal.ppm");
    fs::write(
        &obj,
        "mtllib material.mtl\no Triangle\nv 0 0 0\nv 1 0 0\nv 0 1 0\nusemtl sample\nf 1 2 3\n",
    )
    .expect("write OBJ fixture");
    // A library written on Windows separates directories with `\`, which Blender reads as `/`.
    fs::write(
        &mtl,
        "newmtl sample\nKd 0.8 0.8 0.8\nmap_Kd albedo.ppm\nmap_Bump textures\\normal.ppm\n",
    )
    .expect("write material library fixture");
    fs::write(&texture, "P3\n1 1\n255\n255 0 0\n").expect("write texture fixture");
    fs::create_dir(dir.path().join("textures")).expect("create texture directory");
    fs::write(&normal, "P3\n1 1\n255\n128 128 255\n").expect("write texture fixture");

    let mut recipe = AssetRecipe::cube("dependency-obj", [1.0; 3]);
    recipe.generator = "blender".into();
    recipe.objects[0].geometry = GeometrySource::Import { path: obj.clone() };
    let generator = BlenderGenerator::try_new().expect("initialize Blender runtime");
    let files = generator
        .input_files(&recipe)
        .expect("discover input closure");
    assert_eq!(
        files.into_iter().collect::<BTreeSet<_>>(),
        [
            fs::canonicalize(obj).expect("canonicalize OBJ fixture"),
            fs::canonicalize(mtl).expect("canonicalize material library fixture"),
            fs::canonicalize(texture).expect("canonicalize texture fixture"),
            fs::canonicalize(normal).expect("canonicalize texture fixture")
        ]
        .into_iter()
        .collect::<BTreeSet<PathBuf>>()
    );
}
