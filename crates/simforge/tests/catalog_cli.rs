//! Catalog commands of the CLI (`catalog`, `hash`) and the foundry pack's pinned resources.

use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::Value;
use tempfile::tempdir;

fn simforge() -> Command {
    Command::new(env!("CARGO_BIN_EXE_simforge"))
}

fn catalog_fixture() -> &'static str {
    include_str!("fixtures/catalog/basic.json")
}

#[test]
fn catalog_list_and_show_emit_sorted_asset_declarations() {
    let dir = tempdir().expect("create temporary catalog directory");
    let path = dir.path().join("catalog.json");
    fs::write(&path, catalog_fixture()).expect("write catalog fixture");

    let listed = simforge()
        .args(["catalog", "list"])
        .arg(&path)
        .output()
        .expect("list catalog assets");
    assert!(
        listed.status.success(),
        "{}",
        String::from_utf8_lossy(&listed.stderr)
    );
    let assets: Value = serde_json::from_slice(&listed.stdout).expect("parse catalog list JSON");
    assert_eq!(assets[0]["name"], "alpha");
    assert_eq!(assets[1]["name"], "zeta");
    assert_eq!(assets[0]["kind"], "model");
    assert_eq!(assets[0]["parameters"]["size"]["type"], "vector3");

    let shown = simforge()
        .args(["catalog", "show"])
        .arg(&path)
        .arg("alpha")
        .output()
        .expect("show catalog asset");
    assert!(
        shown.status.success(),
        "{}",
        String::from_utf8_lossy(&shown.stderr)
    );
    let declaration: Value = serde_json::from_slice(&shown.stdout).expect("parse asset JSON");
    assert_eq!(declaration["name"], "alpha");
    assert_eq!(declaration["description"], "Parameterized cube");
    assert!(declaration.get("recipe").is_some());
}

#[test]
fn catalog_recipe_params_set_override_and_generate_share_recipe() {
    let dir = tempdir().expect("create temporary catalog directory");
    let catalog = dir.path().join("catalog.json");
    fs::write(&catalog, catalog_fixture()).expect("write catalog fixture");
    let params = dir.path().join("params.json");
    fs::write(&params, r#"{"size":[2.0, 2.0, 2.0]}"#).expect("write params file");

    let instantiated = simforge()
        .args(["catalog", "recipe"])
        .arg(&catalog)
        .arg("alpha")
        .arg("--params")
        .arg(&params)
        .arg("--set")
        .arg("size=[3.0,3.0,3.0]")
        .output()
        .expect("instantiate catalog recipe");
    assert!(
        instantiated.status.success(),
        "{}",
        String::from_utf8_lossy(&instantiated.stderr)
    );
    let recipe: Value =
        serde_json::from_slice(&instantiated.stdout).expect("parse instantiated recipe");
    assert_eq!(
        recipe["objects"][0]["geometry"]["graph"]["nodes"]["cube"]["size"],
        serde_json::json!([3.0, 3.0, 3.0])
    );
    assert_eq!(recipe["metadata"]["simforge_catalog_asset"], "alpha");

    let duplicate = simforge()
        .args(["catalog", "recipe"])
        .arg(&catalog)
        .arg("alpha")
        .args(["--set", "size=[2,2,2]", "--set", "size=[3,3,3]"])
        .output()
        .expect("reject repeated parameter set");
    assert_eq!(duplicate.status.code(), Some(2));
    assert_eq!(duplicate.stdout, Vec::<u8>::new());
    assert!(String::from_utf8_lossy(&duplicate.stderr).contains("parameter set more than once"));

    let out = dir.path().join("generated");
    let generated = simforge()
        .args(["catalog", "generate"])
        .arg(&catalog)
        .arg("alpha")
        .arg("--set")
        .arg("size=[3.0,3.0,3.0]")
        .arg("--out")
        .arg(&out)
        .arg("--no-cache")
        .output()
        .expect("generate catalog recipe");
    assert!(
        generated.status.success(),
        "{}",
        String::from_utf8_lossy(&generated.stderr)
    );
    let generated: Value =
        serde_json::from_slice(&generated.stdout).expect("parse generation output");
    let recipe_path = dir.path().join("instantiated.json");
    fs::write(&recipe_path, &instantiated.stdout).expect("write instantiated recipe");
    let analyzed = simforge()
        .arg("analyze")
        .arg(&recipe_path)
        .output()
        .expect("analyze instantiated recipe");
    assert!(
        analyzed.status.success(),
        "{}",
        String::from_utf8_lossy(&analyzed.stderr)
    );
    let analysis: Value = serde_json::from_slice(&analyzed.stdout).expect("parse analysis");
    let recipe_hash = analysis["recipe_hash"]
        .as_str()
        .expect("analysis reports a recipe hash");
    assert_eq!(recipe_hash.len(), 64, "{recipe_hash}");
    assert_eq!(
        generated[0]["manifest"]["recipe_hash"].as_str(),
        Some(recipe_hash)
    );
    assert_eq!(
        generated[0]["manifest"]["generator"]["id"],
        recipe["generator"]
    );
    assert_eq!(
        generated[0]["manifest"]["metadata"]["simforge_catalog_asset"],
        "alpha"
    );

    let bounded = simforge()
        .args(["catalog", "generate"])
        .arg(&catalog)
        .arg("alpha")
        .arg("--out")
        .arg(dir.path().join("bounded"))
        .args(["--no-cache", "--max-artifact-bytes", "16"])
        .output()
        .expect("generate catalog recipe under a small artifact bound");
    assert_eq!(bounded.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&bounded.stderr);
    assert!(
        stderr.contains("byte limit") && stderr.trim_end().ends_with(" 16"),
        "{stderr}"
    );
}

#[test]
fn hash_streams_files_and_preserves_argument_order() {
    let dir = tempdir().expect("create temporary hash directory");
    let first = dir.path().join("first.bin");
    let second = dir.path().join("second.bin");
    let empty = dir.path().join("empty.bin");
    fs::write(&first, b"first").expect("write first hash input");
    fs::write(&second, b"second").expect("write second hash input");
    fs::write(&empty, b"").expect("write empty hash input");

    let output = simforge()
        .args(["hash"])
        .arg(&second)
        .arg(&first)
        .arg(&empty)
        .output()
        .expect("hash files");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let results: Value = serde_json::from_slice(&output.stdout).expect("parse hash output");
    assert_eq!(results[0]["path"], second.to_string_lossy().as_ref());
    assert_eq!(results[0]["bytes"], 6);
    assert_eq!(
        results[0]["blake3"],
        blake3::hash(b"second").to_hex().as_str()
    );
    assert_eq!(results[1]["path"], first.to_string_lossy().as_ref());
    assert_eq!(results[1]["bytes"], 5);
    assert_eq!(
        results[1]["blake3"],
        blake3::hash(b"first").to_hex().as_str()
    );
    assert_eq!(results[2]["path"], empty.to_string_lossy().as_ref());
    assert_eq!(results[2]["bytes"], 0);
    assert_eq!(
        results[2]["blake3"],
        "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"
    );

    let directory = simforge()
        .args(["hash"])
        .arg(dir.path())
        .output()
        .expect("reject directory hash input");
    assert_eq!(directory.status.code(), Some(2));
    assert_eq!(directory.stdout, Vec::<u8>::new());
    assert!(String::from_utf8_lossy(&directory.stderr).contains("not a regular file"));
}

#[test]
fn catalog_and_parameter_inputs_are_bounded_regular_files() {
    let dir = tempdir().expect("create temporary catalog directory");
    let catalog = dir.path().join("oversized-catalog.json");
    fs::write(&catalog, vec![b' '; 8_388_609]).expect("write oversized catalog");
    let oversized_catalog = simforge()
        .args(["catalog", "list"])
        .arg(&catalog)
        .output()
        .expect("reject oversized catalog");
    assert_eq!(oversized_catalog.status.code(), Some(2));
    assert_eq!(oversized_catalog.stdout, Vec::<u8>::new());
    assert!(String::from_utf8_lossy(&oversized_catalog.stderr).contains("byte limit"));

    let catalog = dir.path().join("catalog.json");
    fs::write(&catalog, catalog_fixture()).expect("write catalog fixture");
    let params = dir.path().join("oversized-params.json");
    fs::write(&params, vec![b' '; 1_048_577]).expect("write oversized params file");
    let oversized_params = simforge()
        .args(["catalog", "recipe"])
        .arg(&catalog)
        .arg("alpha")
        .arg("--params")
        .arg(&params)
        .output()
        .expect("reject oversized params file");
    assert_eq!(oversized_params.status.code(), Some(2));
    assert_eq!(oversized_params.stdout, Vec::<u8>::new());
    assert!(String::from_utf8_lossy(&oversized_params.stderr).contains("byte limit"));
}

fn instantiate(catalog: &Path, asset: &str, sets: &[&str]) -> Value {
    let mut command = simforge();
    command.args(["catalog", "recipe"]).arg(catalog).arg(asset);
    for set in sets {
        command.arg("--set").arg(set);
    }
    let output = command.output().expect("instantiate catalog recipe");
    assert!(
        output.status.success(),
        "{asset}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("parse instantiated recipe")
}

/// Checks one instantiated foundry recipe: Blender generator, object named after the asset,
/// BLAKE3-pinned resources, and the legacy bake settings on models only.
fn check_foundry_recipe(catalog: &Path, asset: &str, model: bool) {
    let recipe = instantiate(catalog, asset, &[]);
    assert_eq!(recipe["generator"], "blender", "{asset}");
    // Consumers address the object prim by the asset name.
    assert_eq!(recipe["objects"][0]["name"], asset, "{asset}");
    let operations = &recipe["extensions"]["blender:operations"];
    assert_eq!(operations["schema_version"], 2, "{asset}");
    assert!(operations["objects"].get(asset).is_some(), "{asset}");
    for (key, resource) in operations["resources"].as_object().expect("resources") {
        let path = resource["path"].as_str().expect("resolved resource path");
        let bytes = fs::read(path).unwrap_or_else(|error| panic!("{asset}/{key}: {error}"));
        assert_eq!(
            resource["blake3"],
            blake3::hash(&bytes).to_hex().as_str(),
            "{asset}/{key}: {path}"
        );
    }
    let bake = &recipe["extensions"]["blender:bake"];
    if model {
        assert_eq!(bake["schema_version"], 2, "{asset}");
        assert_eq!(bake["unbaked_links"], "use_default", "{asset}");
        assert_ne!(
            bake["maps"].as_array().expect("bake maps").len(),
            0,
            "{asset}"
        );
    } else {
        assert!(bake.is_null(), "{asset} is geometry only");
    }
}

#[test]
fn foundry_catalog_pins_resources_and_matches_legacy_asset_names() {
    // The pack lives in the repository, not in this crate: a packaged crate has no `catalogs`
    // directory beside the workspace, and only then is there nothing to check.
    let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../catalogs");
    if !packs.is_dir() {
        eprintln!("skipped: no asset packs at {}", packs.display());
        return;
    }
    let catalog = packs
        .join("foundry/catalog.json")
        .canonicalize()
        .expect("foundry catalog exists");
    let listed = simforge()
        .args(["catalog", "list"])
        .arg(&catalog)
        .output()
        .expect("list foundry catalog");
    assert!(
        listed.status.success(),
        "{}",
        String::from_utf8_lossy(&listed.stderr)
    );
    let assets: Value = serde_json::from_slice(&listed.stdout).expect("parse catalog list JSON");
    let names: Vec<&str> = assets
        .as_array()
        .expect("asset list")
        .iter()
        .map(|asset| asset["name"].as_str().expect("asset name"))
        .collect();
    // The snake_case asset names of simforge_foundry 0.3.1, as Space Robotics Bench requests them.
    assert_eq!(
        names,
        [
            "asteroid",
            "asteroid_geo",
            "bag_random",
            "bag_random_geo",
            "cubesat",
            "cubesat_geo",
            "hole_geo",
            "mars_rock",
            "mars_surface",
            "mars_surface_geo",
            "module_geo",
            "moon_rock",
            "moon_surface",
            "moon_surface_geo",
            "peg_geo",
            "rock_geo",
            "scoop_random",
            "scoop_random_geo",
            "solar_panel_geo",
        ]
    );

    for entry in assets.as_array().expect("asset list") {
        let asset = entry["name"].as_str().expect("asset name");
        check_foundry_recipe(&catalog, asset, entry["kind"] == "model");
    }

    let moon_rock = instantiate(
        &catalog,
        "moon_rock",
        &["base_color_resolution=64", "scale=[0.2,0.2,0.1]"],
    );
    let maps = moon_rock["extensions"]["blender:bake"]["maps"]
        .as_array()
        .expect("bake maps");
    let base_color = maps
        .iter()
        .find(|map| map["map"] == "base_color")
        .expect("base_color map");
    assert_eq!(base_color["resolution"], 64);
    assert_eq!(base_color["samples"], 3);
    let rock =
        &moon_rock["extensions"]["blender:operations"]["objects"]["moon_rock"]["modifiers"][0];
    assert_eq!(rock["group"], "Rock");
    assert_eq!(
        rock["inputs"]["scale"]["value"],
        serde_json::json!([0.2, 0.2, 0.1])
    );
    assert_eq!(rock["inputs"]["seed"]["kind"], "request_seed");
}
