//! End-to-end CLI workflows: quality reports, raw meshes, batches with cache reuse, and the
//! portable build's handling of Blender recipes.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::{Value, json};
use tempfile::tempdir;

fn simforge() -> Command {
    Command::new(env!("CARGO_BIN_EXE_simforge"))
}

fn cylinder_recipe() -> Value {
    let mut recipe: Value =
        serde_json::from_str(include_str!("../examples/cube.json")).expect("cube example JSON");
    recipe["name"] = json!("workflow-cylinder");
    recipe["objects"][0]["name"] = json!("cylinder");
    recipe["objects"][0]["geometry"]["graph"]["nodes"] = json!({
        "cylinder": {"op": "Cylinder", "radius": 0.5, "depth": 1.25, "segments": 8}
    });
    recipe["objects"][0]["geometry"]["graph"]["output"] = json!("cylinder");
    recipe
}

fn write_json(path: &Path, value: &Value) {
    fs::write(
        path,
        serde_json::to_vec(value).expect("serialize test JSON"),
    )
    .expect("write test JSON");
}

fn write_json_at_limit(path: &Path, value: &Value, limit: usize) {
    let mut bytes = serde_json::to_vec(value).expect("serialize test JSON");
    assert!(bytes.len() <= limit, "test JSON exceeds requested bound");
    bytes.resize(limit, b' ');
    fs::write(path, bytes).expect("write limit-sized test JSON");
}

fn assert_cli_error(output: &Output, expected: &str) {
    assert_eq!(
        output.status.code(),
        Some(2),
        "CLI errors exit with status 2"
    );
    assert_eq!(
        output.stdout,
        [] as [u8; 0],
        "CLI errors write nothing to stdout"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(expected),
        "expected {expected:?} in {stderr:?}"
    );
}

#[test]
fn primitive_recipe_quality_raw_mesh_and_explicit_batch_work_together() {
    let dir = tempdir().expect("temporary workflow directory");
    let recipe_path = dir.path().join("cylinder.json");
    write_json(&recipe_path, &cylinder_recipe());

    assert_primitive_quality(&recipe_path);
    assert_raw_mesh_quality(dir.path());
    assert_explicit_batch_workflow(dir.path());
}

fn assert_primitive_quality(recipe_path: &Path) {
    let quality = simforge()
        .args([
            "quality",
            recipe_path.to_str().expect("recipe path is UTF-8"),
            "--seed",
            "41",
        ])
        .output()
        .expect("run recipe quality command");
    assert!(
        quality.status.success(),
        "{}",
        String::from_utf8_lossy(&quality.stderr)
    );
    let report: Value = serde_json::from_slice(&quality.stdout).expect("quality JSON");
    assert_eq!(
        report["seed"], 41,
        "quality report should preserve the requested seed"
    );
    assert_eq!(
        report["objects"][0]["name"], "cylinder",
        "quality should identify the evaluated object"
    );
    assert_eq!(
        report["objects"][0]["quality"]["vertices"], 18,
        "cylinder vertex count changed"
    );
    assert_eq!(
        report["objects"][0]["quality"]["triangles"], 32,
        "cylinder triangle count changed"
    );
    assert_eq!(
        report["objects"][0]["quality"]["boundary_edges"], 0,
        "closed cylinder should have no boundary edges"
    );
    assert!(
        report["objects"][0]["quality"]["signed_volume"].is_number(),
        "closed cylinder should report signed volume"
    );
}

fn assert_raw_mesh_quality(directory: &Path) {
    let mesh_path = directory.join("triangle.json");
    write_json_at_limit(
        &mesh_path,
        &json!({
            "positions": [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            "triangles": [[0, 1, 2]]
        }),
        1_048_576,
    );
    let raw_quality = simforge()
        .args([
            "mesh-quality",
            mesh_path.to_str().expect("mesh path is UTF-8"),
        ])
        .output()
        .expect("run raw mesh quality command");
    assert!(
        raw_quality.status.success(),
        "{}",
        String::from_utf8_lossy(&raw_quality.stderr)
    );
    let raw_report: Value = serde_json::from_slice(&raw_quality.stdout).expect("mesh quality JSON");
    assert_eq!(
        raw_report["triangles"], 1,
        "raw triangle report should count one face"
    );
    assert_eq!(
        raw_report["boundary_edges"], 3,
        "raw open triangle should have three boundary edges"
    );
    assert_eq!(raw_report["surface_area"], 0.5, "raw triangle area changed");
}

fn assert_explicit_batch_workflow(directory: &Path) {
    let batch_path = directory.join("batch.json");
    write_json(
        &batch_path,
        &json!({
            "schema_version": 1,
            "jobs": [
                {"recipe": cylinder_recipe(), "seed": 41},
                {"recipe": cylinder_recipe(), "seed": 42}
            ]
        }),
    );
    let output_root = directory.join("batch-output");
    let generated = simforge()
        .args([
            "batch",
            batch_path.to_str().expect("batch path is UTF-8"),
            "--out",
            output_root.to_str().expect("output path is UTF-8"),
            "--format",
            "obj",
            "--no-cache",
        ])
        .output()
        .expect("run explicit batch command");
    assert!(
        generated.status.success(),
        "{}",
        String::from_utf8_lossy(&generated.stderr)
    );
    let records: Value = serde_json::from_slice(&generated.stdout).expect("batch result JSON");
    assert_eq!(
        records.as_array().expect("batch results array").len(),
        2,
        "batch should return one record per job"
    );
    for (index, seed) in [41, 42].into_iter().enumerate() {
        assert_eq!(
            records[index]["job_index"], index,
            "batch result order changed"
        );
        assert_eq!(
            records[index]["record"]["manifest"]["seed"], seed,
            "batch result lost its job seed"
        );
        assert_eq!(
            records[index]["record"]["cache_hit"], false,
            "distinct batch jobs should miss the cache"
        );
        let directory = output_root.join(
            records[index]["record"]["directory"]
                .as_str()
                .expect("record directory string"),
        );
        assert!(
            directory.join("manifest.json").is_file(),
            "batch job {index} publishes a manifest"
        );
        assert!(
            directory.join("workflow-cylinder.obj").is_file(),
            "batch job {index} publishes its OBJ"
        );
    }
}

#[test]
fn batch_defaults_to_glb_and_reuses_cache_for_duplicate_jobs() {
    let dir = tempdir().expect("temporary batch directory");
    let batch_path = dir.path().join("duplicates.json");
    let recipe = cylinder_recipe();
    write_json(
        &batch_path,
        &json!({
            "schema_version": 1,
            "jobs": [
                {"recipe": recipe, "seed": 17},
                {"recipe": cylinder_recipe(), "seed": 17}
            ]
        }),
    );
    let output_root = dir.path().join("output");
    let generated = simforge()
        .args([
            "batch",
            batch_path.to_str().expect("batch path is UTF-8"),
            "--out",
            output_root.to_str().expect("output path is UTF-8"),
        ])
        .output()
        .expect("run batch with default format and cache");
    assert!(
        generated.status.success(),
        "{}",
        String::from_utf8_lossy(&generated.stderr)
    );
    let records: Value = serde_json::from_slice(&generated.stdout).expect("batch result JSON");
    assert_eq!(
        records[0]["record"]["cache_hit"], false,
        "first duplicate job should populate the cache"
    );
    assert_eq!(
        records[1]["record"]["cache_hit"], true,
        "second duplicate job should reuse the cached output"
    );
    assert_eq!(
        records[0]["record"]["directory"],
        records[1]["record"]["directory"]
    );
    let directory = output_root.join(
        records[0]["record"]["directory"]
            .as_str()
            .expect("record directory string"),
    );
    assert!(directory.join("workflow-cylinder.glb").is_file());
}

#[test]
#[allow(clippy::too_many_lines)]
fn workflow_inputs_enforce_size_schema_empty_and_json_errors() {
    let dir = tempdir().expect("temporary workflow directory");
    let recipe_path = dir.path().join("recipe.json");
    write_json_at_limit(&recipe_path, &cylinder_recipe(), 1_048_576);
    let at_limit_recipe = simforge()
        .args([
            "quality",
            recipe_path.to_str().expect("recipe path is UTF-8"),
        ])
        .output()
        .expect("run quality command at recipe size limit");
    assert!(
        at_limit_recipe.status.success(),
        "{}",
        String::from_utf8_lossy(&at_limit_recipe.stderr)
    );

    let mut invalid_recipe = cylinder_recipe();
    invalid_recipe["schema_version"] = json!(99);
    write_json(&recipe_path, &invalid_recipe);
    let invalid_quality = simforge()
        .args([
            "quality",
            recipe_path.to_str().expect("recipe path is UTF-8"),
        ])
        .output()
        .expect("run invalid recipe quality command");
    assert_cli_error(&invalid_quality, "invalid recipe");

    fs::write(&recipe_path, vec![b' '; 1_048_577]).expect("write oversized recipe");
    let oversized_recipe = simforge()
        .args([
            "quality",
            recipe_path.to_str().expect("recipe path is UTF-8"),
        ])
        .output()
        .expect("run oversized recipe quality command");
    assert_cli_error(&oversized_recipe, "byte limit");

    let mesh_path = dir.path().join("mesh.json");
    fs::write(&mesh_path, b"{").expect("write malformed mesh JSON");
    let malformed_mesh = simforge()
        .args([
            "mesh-quality",
            mesh_path.to_str().expect("mesh path is UTF-8"),
        ])
        .output()
        .expect("run malformed mesh quality command");
    assert_cli_error(&malformed_mesh, "line 1 column 1");

    fs::write(&mesh_path, vec![b' '; 1_048_577]).expect("write oversized mesh");
    let oversized_mesh = simforge()
        .args([
            "mesh-quality",
            mesh_path.to_str().expect("mesh path is UTF-8"),
        ])
        .output()
        .expect("run oversized mesh quality command");
    assert_cli_error(&oversized_mesh, "byte limit");

    let batch_path = dir.path().join("batch.json");
    write_json(
        &batch_path,
        &json!({"schema_version": 2, "jobs": [{"recipe": cylinder_recipe(), "seed": 1}]}),
    );
    let unsupported_schema = simforge()
        .args([
            "batch",
            batch_path.to_str().expect("batch path is UTF-8"),
            "--out",
            dir.path()
                .join("schema-output")
                .to_str()
                .expect("output path is UTF-8"),
        ])
        .output()
        .expect("run unsupported batch schema command");
    assert_cli_error(
        &unsupported_schema,
        "unsupported generation batch schema version 2",
    );
    assert!(!dir.path().join("schema-output").exists());

    write_json_at_limit(
        &batch_path,
        &json!({"schema_version": 1, "jobs": []}),
        8 * 1_048_576,
    );
    let empty_batch = simforge()
        .args([
            "batch",
            batch_path.to_str().expect("batch path is UTF-8"),
            "--out",
            dir.path()
                .join("empty-output")
                .to_str()
                .expect("output path is UTF-8"),
        ])
        .output()
        .expect("run empty batch command");
    assert_cli_error(&empty_batch, "must contain at least one job");
    assert!(!dir.path().join("empty-output").exists());

    fs::write(&batch_path, b"{").expect("write malformed batch JSON");
    let malformed_batch = simforge()
        .args([
            "batch",
            batch_path.to_str().expect("batch path is UTF-8"),
            "--out",
            dir.path()
                .join("malformed-output")
                .to_str()
                .expect("output path is UTF-8"),
        ])
        .output()
        .expect("run malformed batch command");
    assert_cli_error(&malformed_batch, "line 1 column 1");

    fs::write(&batch_path, vec![b' '; 8 * 1_048_576 + 1]).expect("write oversized batch");
    let oversized_batch = simforge()
        .args([
            "batch",
            batch_path.to_str().expect("batch path is UTF-8"),
            "--out",
            dir.path()
                .join("oversized-output")
                .to_str()
                .expect("output path is UTF-8"),
        ])
        .output()
        .expect("run oversized batch command");
    assert_cli_error(&oversized_batch, "byte limit");
}

#[test]
fn batch_structural_preflight_precedes_blender_worker_construction() {
    let dir = tempdir().expect("temporary batch directory");
    let batch_path = dir.path().join("invalid-later-blender-job.json");
    let mut invalid_blender_recipe = cylinder_recipe();
    invalid_blender_recipe["generator"] = json!("blender");
    invalid_blender_recipe["schema_version"] = json!(99);
    write_json(
        &batch_path,
        &json!({
            "schema_version": 1,
            "jobs": [
                {"recipe": cylinder_recipe(), "seed": 1},
                {"recipe": invalid_blender_recipe, "seed": 2}
            ]
        }),
    );
    let sentinel = dir.path().join("missing-worker");
    let output = simforge()
        .env("SIMFORGE_WORKER_EXECUTABLE", &sentinel)
        .args([
            "batch",
            batch_path.to_str().expect("batch path is UTF-8"),
            "--out",
            dir.path()
                .join("output")
                .to_str()
                .expect("output path is UTF-8"),
        ])
        .output()
        .expect("run invalid batch with worker sentinel");
    assert_cli_error(&output, "invalid recipe");
    assert!(!String::from_utf8_lossy(&output.stderr).contains("SIMFORGE_WORKER_EXECUTABLE"));
    assert!(!sentinel.exists());
}

#[test]
fn portable_build_names_the_blender_build_for_blender_recipes() {
    let dir = tempdir().expect("temporary recipe directory");
    let recipe_path = dir.path().join("blender.json");
    let mut recipe = cylinder_recipe();
    recipe["generator"] = json!("blender");
    write_json(&recipe_path, &recipe);
    let output = simforge()
        .arg("generate")
        .arg(&recipe_path)
        .arg("--out")
        .arg(dir.path().join("output"))
        .output()
        .expect("run blender recipe on the portable build");
    assert_cli_error(&output, "crates/simforge_blender");
    assert!(!dir.path().join("output").exists(), "nothing is published");
}

#[test]
fn new_commands_preserve_existing_help_and_default_output() {
    let help = simforge().arg("--help").output().expect("show CLI help");
    assert!(help.status.success());
    let help = String::from_utf8_lossy(&help.stdout);
    for command in [
        "generate",
        "validate",
        "inspect",
        "verify",
        "analyze",
        "quality",
        "mesh-quality",
        "batch",
    ] {
        assert!(help.contains(command), "help omitted {command}: {help}");
    }
    let clean = help
        .lines()
        .find(|line| line.trim_start().starts_with("clean "))
        .expect("clean help");
    assert!(
        clean.contains("--yes")
            && clean.contains("delete")
            && clean.contains("after generation in this directory finishes"),
        "{clean}"
    );

    let dir = tempdir().expect("temporary workflow directory");
    let recipe_path = dir.path().join("recipe.json");
    write_json(&recipe_path, &cylinder_recipe());
    let generated = simforge()
        .current_dir(dir.path())
        .args(["generate", "recipe.json", "--no-cache"])
        .output()
        .expect("run generation with default output directory");
    assert!(
        generated.status.success(),
        "{}",
        String::from_utf8_lossy(&generated.stderr)
    );
    let records: Value = serde_json::from_slice(&generated.stdout).expect("generation JSON");
    let directory = dir.path().join("simforge-output").join(
        records[0]["directory"]
            .as_str()
            .expect("generation directory string"),
    );
    assert!(directory.join("manifest.json").is_file());
}
