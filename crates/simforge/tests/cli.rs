use std::fs;
use std::process::Command;

use serde_json::Value;
use tempfile::tempdir;

fn simforge() -> Command {
    Command::new(env!("CARGO_BIN_EXE_simforge"))
}

#[cfg(unix)]
#[test]
fn cli_rejects_fifo_inputs() {
    let dir = tempdir().expect("create temporary directory for FIFO CLI test");
    let fifo = dir.path().join("input.fifo");
    let created = Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .expect("run mkfifo to create CLI input fixture");
    assert!(created.success(), "mkfifo failed with {created}");

    let fifo = fifo.to_str().expect("FIFO path is UTF-8");
    let batch_out = dir.path().join("batch-out");
    let batch_out = batch_out.to_str().expect("batch output path is UTF-8");
    let cases = [
        vec!["validate", fifo],
        vec!["mesh-quality", fifo],
        vec!["batch", fifo, "--out", batch_out],
        vec!["inspect", fifo],
        vec!["verify", fifo],
    ];

    for args in cases {
        let output = simforge()
            .args(&args)
            .output()
            .expect("run CLI command with FIFO input");
        assert_eq!(output.status.code(), Some(2), "args: {args:?}");
        assert_eq!(output.stdout, Vec::<u8>::new(), "args: {args:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("not a regular file"),
            "unexpected error for {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn format_help_and_parser_keep_canonical_lowercase_values_in_order() {
    let help = simforge()
        .args(["generate", "--help"])
        .output()
        .expect("show generate help");
    assert!(help.status.success());
    let help = String::from_utf8_lossy(&help.stdout);
    let expected =
        "[possible values: obj, stl, ply, glb, gltf, sdf, blend, abc, fbx, usd, usda, usdc, usdz]";
    assert!(help.contains(expected), "format help changed: {help}");

    for format in [
        "obj", "stl", "ply", "glb", "gltf", "sdf", "blend", "abc", "fbx", "usd", "usda", "usdc",
        "usdz",
    ] {
        let output = simforge()
            .args(["verify", "missing-output", "--format", format])
            .output()
            .expect("parse canonical format");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            !stderr.contains("invalid value"),
            "canonical format {format} rejected: {stderr}"
        );
    }

    let uppercase = simforge()
        .args(["verify", "missing-output", "--format", "GLB"])
        .output()
        .expect("parse uppercase format");
    assert_eq!(uppercase.status.code(), Some(2));
    assert_eq!(uppercase.stdout, Vec::<u8>::new());
    let stderr = String::from_utf8_lossy(&uppercase.stderr);
    assert!(
        stderr.contains("invalid value 'GLB'"),
        "unexpected error: {stderr}"
    );
    assert!(
        stderr.contains("possible values: obj, stl, ply, glb"),
        "unexpected values: {stderr}"
    );
}

#[test]
fn missing_recipe_reports_path_and_preserves_error_output_contract() {
    let dir = tempdir().expect("create temporary directory for missing-recipe test");
    let missing_path = dir.path().join("missing recipe.json");

    let output = simforge()
        .args([
            "validate",
            missing_path
                .to_str()
                .expect("temporary recipe path is UTF-8"),
        ])
        .output()
        .expect("run missing-recipe validation command");

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(output.stdout, Vec::<u8>::new());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains(
            missing_path
                .to_str()
                .expect("temporary recipe path is UTF-8")
        ),
        "stderr did not include requested path: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[allow(clippy::too_many_lines)] // Keep this end-to-end CLI command sequence and its assertions together.
#[test]
fn example_validate_and_generate_emit_json_and_real_artifact() {
    let dir = tempdir().expect("create temporary directory for CLI workflow test");
    let recipe_path = dir.path().join("cube.json");
    let example = simforge()
        .args(["example", "cube"])
        .output()
        .expect("run cube example command");
    assert!(
        example.status.success(),
        "{}",
        String::from_utf8_lossy(&example.stderr)
    );
    let recipe: Value = serde_json::from_slice(&example.stdout).expect("parse cube example JSON");
    fs::write(
        &recipe_path,
        serde_json::to_vec(&recipe).expect("serialize cube recipe JSON"),
    )
    .expect("write cube recipe fixture");

    let validated = simforge()
        .args([
            "validate",
            recipe_path.to_str().expect("cube recipe path is UTF-8"),
        ])
        .output()
        .expect("run cube validation command");
    assert!(
        validated.status.success(),
        "{}",
        String::from_utf8_lossy(&validated.stderr)
    );
    assert!(
        serde_json::from_slice::<Value>(&validated.stdout).expect("parse cube validation JSON")["valid"]
            .as_bool()
            .expect("validation report contains a boolean valid field")
    );

    let terrain = simforge()
        .args(["example", "terrain"])
        .output()
        .expect("run terrain example command");
    assert!(terrain.status.success());
    let terrain_path = dir.path().join("terrain.json");
    fs::write(&terrain_path, terrain.stdout).expect("write terrain recipe fixture");
    let terrain_validation = simforge()
        .args([
            "validate",
            terrain_path.to_str().expect("terrain recipe path is UTF-8"),
        ])
        .output()
        .expect("run terrain validation command");
    assert!(
        terrain_validation.status.success(),
        "{}",
        String::from_utf8_lossy(&terrain_validation.stderr)
    );

    let output_root = dir.path().join("out");
    let generated = simforge()
        .args([
            "gen",
            recipe_path
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
            "--out",
            output_root
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
            "--seed",
            "17",
        ])
        .output()
        .expect("run initial artifact generation command");
    assert!(
        generated.status.success(),
        "{}",
        String::from_utf8_lossy(&generated.stderr)
    );
    let records: Value = serde_json::from_slice(&generated.stdout).expect("parse CLI JSON output");
    let artifact = output_root
        .join(
            records[0]["directory"]
                .as_str()
                .expect("JSON path field is a string"),
        )
        .join(
            records[0]["manifest"]["artifacts"][0]["path"]
                .as_str()
                .expect("JSON path field is a string"),
        );
    assert!(
        artifact.is_file(),
        "missing generated artifact: {artifact:?}"
    );

    let cached = simforge()
        .args([
            "generate",
            recipe_path
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
            "--out",
            output_root
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
            "--seed",
            "17",
        ])
        .output()
        .expect("run cached artifact generation command");
    assert!(
        cached.status.success(),
        "{}",
        String::from_utf8_lossy(&cached.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&cached.stdout).expect("parse CLI JSON output")[0]["cache_hit"],
        true
    );

    let uncached = simforge()
        .args([
            "generate",
            recipe_path
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
            "--out",
            output_root
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
            "--seed",
            "17",
            "--no-cache",
        ])
        .output()
        .expect("run uncached artifact generation command");
    assert!(
        uncached.status.success(),
        "{}",
        String::from_utf8_lossy(&uncached.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&uncached.stdout).expect("parse CLI JSON output")[0]["cache_hit"],
        false
    );

    let inspected = simforge()
        .args([
            "inspect",
            output_root
                .join(
                    records[0]["directory"]
                        .as_str()
                        .expect("JSON path field is a string"),
                )
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
        ])
        .output()
        .expect("inspect generated artifact directory");
    assert!(
        inspected.status.success(),
        "{}",
        String::from_utf8_lossy(&inspected.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&inspected.stdout).expect("parse CLI JSON output")["type"],
        "manifest"
    );
}

#[test]
fn generation_handles_zero_count_overflow_and_invalid_recipe() {
    let dir = tempdir().expect("create temporary directory for CLI test");
    let recipe_path = dir.path().join("cube.json");
    fs::write(&recipe_path, include_str!("../examples/cube.json")).expect("write CLI test fixture");

    let zero_root = dir.path().join("zero");
    let zero = simforge()
        .args([
            "generate",
            recipe_path
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
            "--out",
            zero_root
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
            "--count",
            "0",
        ])
        .output()
        .expect("run zero-count generation command");
    assert!(
        zero.status.success(),
        "{}",
        String::from_utf8_lossy(&zero.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&zero.stdout).expect("parse CLI JSON output"),
        serde_json::json!([])
    );
    assert!(!zero_root.exists());

    let overflow = simforge()
        .args([
            "generate",
            recipe_path
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
            "--out",
            dir.path()
                .join("overflow")
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
            "--seed",
            &u64::MAX.to_string(),
            "--count",
            "2",
        ])
        .output()
        .expect("run overflowing-seed generation command");
    assert!(!overflow.status.success());
    assert!(String::from_utf8_lossy(&overflow.stderr).contains("overflows"));

    let too_many = simforge()
        .args([
            "generate",
            recipe_path
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
            "--count",
            "10001",
        ])
        .output()
        .expect("run excessive-count generation command");
    assert!(!too_many.status.success());
    assert!(String::from_utf8_lossy(&too_many.stderr).contains("count exceeds"));

    let mut bad_recipe: Value = serde_json::from_str(include_str!("../examples/cube.json"))
        .expect("parse cube recipe fixture JSON");
    bad_recipe["schema_version"] = serde_json::json!(99);
    fs::write(
        &recipe_path,
        serde_json::to_vec(&bad_recipe).expect("serialize invalid recipe fixture JSON"),
    )
    .expect("write invalid recipe fixture");
    let invalid = simforge()
        .args([
            "validate",
            recipe_path
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
        ])
        .output()
        .expect("validate invalid recipe command");
    assert!(!invalid.status.success());
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("invalid recipe"));

    fs::write(&recipe_path, vec![b' '; 1_048_577]).expect("write CLI test fixture");
    let oversized = simforge()
        .args([
            "validate",
            recipe_path
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
        ])
        .output()
        .expect("validate oversized recipe command");
    assert!(!oversized.status.success());
    assert!(String::from_utf8_lossy(&oversized.stderr).contains("byte limit"));
}

#[allow(clippy::too_many_lines)] // Keep artifact generation, corruption, and failure checks in one lifecycle test.
#[test]
fn verify_checks_real_artifacts_and_reports_manifest_failures() {
    let dir = tempdir().expect("create temporary directory for CLI test");
    let recipe_path = dir.path().join("cube.data");
    fs::write(&recipe_path, include_str!("../examples/cube.json")).expect("write CLI test fixture");
    let output_root = dir.path().join("out");
    let generated = simforge()
        .args([
            "generate",
            recipe_path
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
            "--out",
            output_root
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
            "--no-cache",
        ])
        .output()
        .expect("generate artifact for verification test");
    assert!(
        generated.status.success(),
        "{}",
        String::from_utf8_lossy(&generated.stderr)
    );
    let record: Value = serde_json::from_slice(&generated.stdout).expect("parse CLI JSON output");
    let directory = output_root.join(
        record[0]["directory"]
            .as_str()
            .expect("JSON path field is a string"),
    );
    let valid = simforge()
        .args([
            "verify",
            directory
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
            "--format",
            "glb",
        ])
        .output()
        .expect("verify generated artifact command");
    assert!(
        valid.status.success(),
        "{}",
        String::from_utf8_lossy(&valid.stderr)
    );
    let report: Value = serde_json::from_slice(&valid.stdout).expect("parse CLI JSON output");
    assert_eq!(
        report["manifest"]["artifacts"]
            .as_array()
            .expect("manifest artifacts field is an array")
            .len(),
        1
    );
    assert_eq!(
        report["total_bytes"],
        report["manifest"]["artifacts"][0]["bytes"]
    );
    let over_limit = simforge()
        .args([
            "verify",
            directory
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
            "--max-bytes",
            "1",
        ])
        .output()
        .expect("verify artifact over byte limit command");
    assert_eq!(over_limit.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&over_limit.stderr).contains("byte limit"));

    let manifest_path = directory.join("manifest.json");
    let manifest_bytes = fs::read(&manifest_path).expect("read generated manifest fixture");
    let manifest: Value =
        serde_json::from_slice(&manifest_bytes).expect("parse generated manifest fixture");
    let artifact_path = directory.join(
        manifest["artifacts"][0]["path"]
            .as_str()
            .expect("JSON path field is a string"),
    );
    fs::write(&artifact_path, b"corrupt").expect("corrupt generated artifact fixture");
    let corrupt = simforge()
        .args([
            "verify",
            manifest_path
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
        ])
        .output()
        .expect("verify corrupted manifest artifact command");
    assert_eq!(corrupt.status.code(), Some(2));
    assert_eq!(corrupt.stdout, Vec::<u8>::new());
    assert!(String::from_utf8_lossy(&corrupt.stderr).contains("digest"));

    fs::remove_file(&artifact_path).expect("remove corrupted artifact fixture");
    let missing = simforge()
        .args([
            "verify",
            directory
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
        ])
        .output()
        .expect("verify missing artifact command");
    assert_eq!(missing.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&missing.stderr).contains("artifact"));
}

#[test]
fn analyze_matches_generated_hash_seed_and_metrics_and_rejects_invalid_input() {
    let dir = tempdir().expect("create temporary directory for CLI test");
    let recipe_path = dir.path().join("cube.json");
    fs::write(&recipe_path, include_str!("../examples/cube.json")).expect("write CLI test fixture");
    let analyzed = simforge()
        .args([
            "analyze",
            recipe_path
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
            "--seed",
            "41",
        ])
        .output()
        .expect("analyze native recipe command");
    assert!(
        analyzed.status.success(),
        "{}",
        String::from_utf8_lossy(&analyzed.stderr)
    );
    let analysis: Value = serde_json::from_slice(&analyzed.stdout).expect("parse CLI JSON output");
    assert!(!dir.path().join("out").exists());

    let generated = simforge()
        .args([
            "generate",
            recipe_path
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
            "--out",
            dir.path()
                .join("out")
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
            "--seed",
            "41",
            "--no-cache",
        ])
        .output()
        .expect("generate recipe for analysis comparison");
    assert!(
        generated.status.success(),
        "{}",
        String::from_utf8_lossy(&generated.stderr)
    );
    let records: Value = serde_json::from_slice(&generated.stdout).expect("parse CLI JSON output");
    let manifest = &records[0]["manifest"];
    assert_eq!(analysis["recipe_hash"], manifest["recipe_hash"]);
    assert_eq!(analysis["generator"], manifest["generator"]);
    assert_eq!(analysis["seed"], manifest["seed"]);
    assert_eq!(analysis["metrics"], manifest["metrics"]);

    let invalid_recipe = dir.path().join("invalid.json");
    let mut invalid_recipe_json: Value =
        serde_json::from_str(include_str!("../examples/cube.json"))
            .expect("parse cube recipe fixture JSON");
    invalid_recipe_json["schema_version"] = serde_json::json!(99);
    fs::write(
        &invalid_recipe,
        serde_json::to_vec(&invalid_recipe_json).expect("serialize invalid recipe fixture JSON"),
    )
    .expect("write invalid recipe fixture");
    let invalid = simforge()
        .args([
            "analyze",
            invalid_recipe
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
        ])
        .output()
        .expect("analyze invalid recipe command");
    assert_eq!(invalid.status.code(), Some(2));
    assert_eq!(invalid.stdout, Vec::<u8>::new());
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("invalid recipe"));

    let missing = simforge()
        .args([
            "verify",
            dir.path()
                .join("missing")
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
        ])
        .output()
        .expect("verify missing output path command");
    assert_eq!(missing.status.code(), Some(2));
    assert_eq!(missing.stdout, Vec::<u8>::new());
}

#[test]
fn inspect_uses_manifest_cap_without_raising_recipe_cap() {
    let dir = tempdir().expect("create temporary directory for CLI test");
    let recipe_path = dir.path().join("cube.json");
    fs::write(&recipe_path, include_str!("../examples/cube.json")).expect("write CLI test fixture");
    let generated = simforge()
        .args([
            "generate",
            recipe_path
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
            "--out",
            dir.path()
                .join("out")
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
            "--no-cache",
        ])
        .output()
        .expect("generate artifact for manifest inspection test");
    assert!(
        generated.status.success(),
        "{}",
        String::from_utf8_lossy(&generated.stderr)
    );
    let records: Value = serde_json::from_slice(&generated.stdout).expect("parse CLI JSON output");
    let manifest_path = dir
        .path()
        .join("out")
        .join(
            records[0]["directory"]
                .as_str()
                .expect("JSON path field is a string"),
        )
        .join("manifest.json");

    let manifest_bytes = fs::read(&manifest_path).expect("read generated manifest fixture");
    let mut manifest: Value =
        serde_json::from_slice(&manifest_bytes).expect("parse generated manifest fixture");
    manifest["metadata"]["padding"] = serde_json::json!("x".repeat(1_100_000));
    fs::write(
        &manifest_path,
        serde_json::to_vec(&manifest).expect("serialize enlarged manifest fixture"),
    )
    .expect("write enlarged manifest fixture");
    let large_manifest = simforge()
        .args([
            "inspect",
            manifest_path
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
        ])
        .output()
        .expect("inspect enlarged manifest command");
    assert!(
        large_manifest.status.success(),
        "{}",
        String::from_utf8_lossy(&large_manifest.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&large_manifest.stdout).expect("parse CLI JSON output")["type"],
        "manifest"
    );

    fs::write(&manifest_path, vec![b' '; 8 * 1024 * 1024 + 1])
        .expect("write oversized manifest fixture");
    let oversized_manifest = simforge()
        .args([
            "inspect",
            manifest_path
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
        ])
        .output()
        .expect("inspect oversized manifest command");
    assert_eq!(oversized_manifest.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&oversized_manifest.stderr).contains("byte limit"));

    let mut oversized_recipe: Value = serde_json::from_str(include_str!("../examples/cube.json"))
        .expect("parse cube recipe fixture JSON");
    oversized_recipe["metadata"] = serde_json::json!({"padding": "x".repeat(1_100_000)});
    fs::write(
        &recipe_path,
        serde_json::to_vec(&oversized_recipe).expect("serialize oversized recipe fixture"),
    )
    .expect("write oversized recipe fixture");
    let oversized_recipe = simforge()
        .args([
            "inspect",
            recipe_path
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
        ])
        .output()
        .expect("inspect oversized recipe command");
    assert_eq!(oversized_recipe.status.code(), Some(2));
    assert_eq!(oversized_recipe.stdout, Vec::<u8>::new());
    assert!(String::from_utf8_lossy(&oversized_recipe.stderr).contains("not a valid manifest"));
}
