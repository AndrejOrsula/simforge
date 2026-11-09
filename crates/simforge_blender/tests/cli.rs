//! The Blender-capable `simforge` binary routes the `blender` generator to the isolated worker
//! and keeps the portable commands; none of these checks starts Blender.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::{Value, json};
use tempfile::tempdir;

fn simforge() -> Command {
    Command::new(env!("CARGO_BIN_EXE_simforge"))
}

fn blender_recipe() -> Value {
    let mut recipe: Value = serde_json::from_str(include_str!("../../simforge/examples/cube.json"))
        .expect("cube example JSON");
    recipe["generator"] = json!("blender");
    recipe
}

fn write_json(path: &Path, value: &Value) {
    fs::write(
        path,
        serde_json::to_vec(value).expect("serialize test JSON"),
    )
    .expect("write JSON");
}

fn assert_cli_error(output: &Output, expected: &str) {
    assert_eq!(output.status.code(), Some(2), "a rejected command exits 2");
    assert_eq!(
        output.stdout,
        [] as [u8; 0],
        "a rejected command prints nothing on stdout"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(expected),
        "expected {expected:?} in {stderr:?}"
    );
}

#[test]
fn blender_generation_and_listing_reach_the_isolated_worker() {
    let dir = tempdir().expect("temporary directory");
    let recipe = dir.path().join("blender.json");
    write_json(&recipe, &blender_recipe());
    let sentinel = dir.path().join("missing-worker");
    let generate = simforge()
        .env("SIMFORGE_WORKER_EXECUTABLE", &sentinel)
        .arg("generate")
        .arg(&recipe)
        .arg("--out")
        .arg(dir.path().join("output"))
        .output()
        .expect("run generate");
    assert_cli_error(&generate, "SIMFORGE_WORKER_EXECUTABLE");
    let generators = simforge()
        .env("SIMFORGE_WORKER_EXECUTABLE", &sentinel)
        .arg("generators")
        .output()
        .expect("run generators");
    assert_cli_error(&generators, "SIMFORGE_WORKER_EXECUTABLE");
    assert!(!sentinel.exists());
}

#[test]
fn batch_preflight_precedes_worker_construction() {
    let dir = tempdir().expect("temporary directory");
    let mut invalid = blender_recipe();
    invalid["schema_version"] = json!(99);
    let batch = dir.path().join("batch.json");
    write_json(
        &batch,
        &json!({"schema_version": 1, "jobs": [{"recipe": blender_recipe(), "seed": 1}, {"recipe": invalid, "seed": 2}]}),
    );
    let sentinel = dir.path().join("missing-worker");
    let output = simforge()
        .env("SIMFORGE_WORKER_EXECUTABLE", &sentinel)
        .arg("batch")
        .arg(&batch)
        .arg("--out")
        .arg(dir.path().join("output"))
        .output()
        .expect("run batch");
    assert_cli_error(&output, "invalid recipe");
    assert!(!String::from_utf8_lossy(&output.stderr).contains("SIMFORGE_WORKER_EXECUTABLE"));
}

#[test]
fn portable_commands_are_unchanged() {
    let output = simforge()
        .args(["example", "cube"])
        .output()
        .expect("run example");
    assert!(output.status.success());
    let example: Value = serde_json::from_slice(&output.stdout).expect("example JSON");
    let expected: Value = serde_json::from_str(include_str!("../../simforge/examples/cube.json"))
        .expect("cube example JSON");
    assert_eq!(example, expected);
}
