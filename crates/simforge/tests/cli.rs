use std::{fs, process::Command};

use serde_json::Value;
use tempfile::tempdir;

fn simforge() -> Command {
    Command::new(env!("CARGO_BIN_EXE_simforge"))
}

#[test]
fn missing_recipe_reports_path_and_preserves_error_output_contract() {
    let dir = tempdir().unwrap();
    let missing_path = dir.path().join("missing recipe.json");

    let output = simforge()
        .args(["validate", missing_path.to_str().unwrap()])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains(missing_path.to_str().unwrap()),
        "stderr did not include requested path: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn example_validate_and_generate_emit_json_and_real_artifact() {
    let dir = tempdir().unwrap();
    let recipe_path = dir.path().join("cube.json");
    let example = simforge().args(["example", "cube"]).output().unwrap();
    assert!(
        example.status.success(),
        "{}",
        String::from_utf8_lossy(&example.stderr)
    );
    let recipe: Value = serde_json::from_slice(&example.stdout).unwrap();
    fs::write(&recipe_path, serde_json::to_vec(&recipe).unwrap()).unwrap();

    let validated = simforge()
        .args(["validate", recipe_path.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        validated.status.success(),
        "{}",
        String::from_utf8_lossy(&validated.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&validated.stdout).unwrap()["valid"],
        true
    );

    let terrain = simforge().args(["example", "terrain"]).output().unwrap();
    assert!(terrain.status.success());
    let terrain_path = dir.path().join("terrain.json");
    fs::write(&terrain_path, terrain.stdout).unwrap();
    let terrain_validation = simforge()
        .args(["validate", terrain_path.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        terrain_validation.status.success(),
        "{}",
        String::from_utf8_lossy(&terrain_validation.stderr)
    );

    let output_root = dir.path().join("out");
    let generated = simforge()
        .args([
            "gen",
            recipe_path.to_str().unwrap(),
            "--out",
            output_root.to_str().unwrap(),
            "--seed",
            "17",
        ])
        .output()
        .unwrap();
    assert!(
        generated.status.success(),
        "{}",
        String::from_utf8_lossy(&generated.stderr)
    );
    let records: Value = serde_json::from_slice(&generated.stdout).unwrap();
    let artifact = output_root
        .join(records[0]["directory"].as_str().unwrap())
        .join(
            records[0]["manifest"]["artifacts"][0]["path"]
                .as_str()
                .unwrap(),
        );
    assert!(
        artifact.is_file(),
        "missing generated artifact: {artifact:?}"
    );

    let cached = simforge()
        .args([
            "generate",
            recipe_path.to_str().unwrap(),
            "--out",
            output_root.to_str().unwrap(),
            "--seed",
            "17",
        ])
        .output()
        .unwrap();
    assert!(
        cached.status.success(),
        "{}",
        String::from_utf8_lossy(&cached.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&cached.stdout).unwrap()[0]["cache_hit"],
        true
    );

    let uncached = simforge()
        .args([
            "generate",
            recipe_path.to_str().unwrap(),
            "--out",
            output_root.to_str().unwrap(),
            "--seed",
            "17",
            "--no-cache",
        ])
        .output()
        .unwrap();
    assert!(
        uncached.status.success(),
        "{}",
        String::from_utf8_lossy(&uncached.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&uncached.stdout).unwrap()[0]["cache_hit"],
        false
    );

    let inspected = simforge()
        .args([
            "inspect",
            output_root
                .join(records[0]["directory"].as_str().unwrap())
                .to_str()
                .unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        inspected.status.success(),
        "{}",
        String::from_utf8_lossy(&inspected.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&inspected.stdout).unwrap()["type"],
        "manifest"
    );
}

#[test]
fn generation_handles_zero_count_overflow_and_invalid_recipe() {
    let dir = tempdir().unwrap();
    let recipe_path = dir.path().join("cube.json");
    fs::write(&recipe_path, include_str!("../examples/cube.json")).unwrap();

    let zero_root = dir.path().join("zero");
    let zero = simforge()
        .args([
            "generate",
            recipe_path.to_str().unwrap(),
            "--out",
            zero_root.to_str().unwrap(),
            "--count",
            "0",
        ])
        .output()
        .unwrap();
    assert!(
        zero.status.success(),
        "{}",
        String::from_utf8_lossy(&zero.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&zero.stdout).unwrap(),
        serde_json::json!([])
    );
    assert!(!zero_root.exists());

    let overflow = simforge()
        .args([
            "generate",
            recipe_path.to_str().unwrap(),
            "--out",
            dir.path().join("overflow").to_str().unwrap(),
            "--seed",
            &u64::MAX.to_string(),
            "--count",
            "2",
        ])
        .output()
        .unwrap();
    assert!(!overflow.status.success());
    assert!(String::from_utf8_lossy(&overflow.stderr).contains("overflows"));

    let too_many = simforge()
        .args([
            "generate",
            recipe_path.to_str().unwrap(),
            "--count",
            "10001",
        ])
        .output()
        .unwrap();
    assert!(!too_many.status.success());
    assert!(String::from_utf8_lossy(&too_many.stderr).contains("count exceeds"));

    let mut bad_recipe: Value =
        serde_json::from_str(include_str!("../examples/cube.json")).unwrap();
    bad_recipe["schema_version"] = serde_json::json!(99);
    fs::write(&recipe_path, serde_json::to_vec(&bad_recipe).unwrap()).unwrap();
    let invalid = simforge()
        .args(["validate", recipe_path.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(!invalid.status.success());
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("invalid recipe"));

    fs::write(&recipe_path, vec![b' '; 1_048_577]).unwrap();
    let oversized = simforge()
        .args(["validate", recipe_path.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(!oversized.status.success());
    assert!(String::from_utf8_lossy(&oversized.stderr).contains("byte limit"));
}
