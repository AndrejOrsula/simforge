//! The portable CLI's commands, input bounds, error contract and `clean` behavior.

use std::fs;
#[cfg(unix)]
use std::os::unix::fs as unix_fs;
use std::path::Path;
use std::process::Command;

use serde_json::Value;
use simforge::Engine;
use simforge::cli::{Backends, DEFAULT_WORKER_TIMEOUT, NativeOnly};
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
    let artifacts = records[0]["manifest"]["artifacts"]
        .as_array()
        .expect("manifest artifacts field is an array");
    assert_eq!(artifacts.len(), 1, "default generation writes one GLB");
    assert_eq!(artifacts[0]["format"], "glb");
    let glb = fs::read(&artifact).expect("read generated GLB");
    let header_word = |offset: usize| {
        u32::from_le_bytes(
            glb[offset..offset + 4]
                .try_into()
                .expect("GLB header word is four bytes"),
        )
    };
    assert_eq!(&glb[..4], b"glTF", "GLB magic");
    assert_eq!(header_word(4), 2, "GLB container version");
    assert_eq!(
        usize::try_from(header_word(8)).expect("GLB length fits usize"),
        glb.len()
    );
    assert_eq!(artifacts[0]["bytes"], serde_json::json!(glb.len()));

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
            "--out",
            dir.path()
                .join("too-many")
                .to_str()
                .expect("temporary CLI path is valid UTF-8"),
            "--count",
            "10001",
        ])
        .output()
        .expect("run excessive-count generation command");
    assert!(!too_many.status.success());
    assert!(String::from_utf8_lossy(&too_many.stderr).contains("count exceeds"));
    assert!(!dir.path().join("too-many").exists());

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

#[cfg(unix)]
#[test]
fn clean_lists_then_removes_only_engine_owned_entries() {
    let dir = tempdir().expect("create temporary directory for CLI test");
    let recipe_path = dir.path().join("cube.json");
    fs::write(&recipe_path, include_str!("../examples/cube.json")).expect("write CLI test fixture");
    let root = dir.path().join("out");
    let generated = simforge()
        .arg("generate")
        .arg(&recipe_path)
        .arg("--out")
        .arg(&root)
        .output()
        .expect("generate into the output root");
    assert!(
        generated.status.success(),
        "{}",
        String::from_utf8_lossy(&generated.stderr)
    );
    let records: Value = serde_json::from_slice(&generated.stdout).expect("parse CLI JSON output");
    let published = records[0]["directory"]
        .as_str()
        .expect("published directory");
    let stage = root.join(".simforge-stage-left");
    fs::create_dir(&stage).expect("create leftover staging directory");
    fs::write(stage.join("partial.glb"), b"partial").expect("write staged file");
    let keep_file = root.join("notes.txt");
    fs::write(&keep_file, b"keep").expect("write unrelated file");
    let keyless = root.join("a".repeat(64));
    fs::create_dir(&keyless).expect("create key-named directory without manifest");
    let outside = dir.path().join("outside");
    fs::create_dir(&outside).expect("create symlink target");
    fs::write(outside.join("manifest.json"), b"{}").expect("write symlink target manifest");
    unix_fs::symlink(&outside, root.join("b".repeat(64))).expect("create symlink");

    let listed = simforge()
        .arg("clean")
        .arg(&root)
        .output()
        .expect("list engine-owned entries");
    assert!(
        listed.status.success(),
        "{}",
        String::from_utf8_lossy(&listed.stderr)
    );
    let listed: Value = serde_json::from_slice(&listed.stdout).expect("parse clean listing");
    assert_eq!(listed["removed"], false);
    let paths: Vec<&str> = listed["entries"]
        .as_array()
        .expect("entry list")
        .iter()
        .map(|entry| entry["path"].as_str().expect("entry path"))
        .collect();
    let mut expected = vec![published.to_owned(), stage.display().to_string()];
    expected.sort();
    assert_eq!(paths, expected);
    assert!(listed["bytes"].as_u64().expect("byte total") > 7);
    assert!(stage.exists() && Path::new(published).exists());

    assert_clean_lists_through_symlinked_root(&root, &dir.path().join("linked-out"), &listed);

    let removed = simforge()
        .args(["clean", "--yes"])
        .arg(&root)
        .output()
        .expect("remove engine-owned entries");
    assert!(
        removed.status.success(),
        "{}",
        String::from_utf8_lossy(&removed.stderr)
    );
    let removed: Value = serde_json::from_slice(&removed.stdout).expect("parse clean result");
    assert_eq!(removed["removed"], true);
    assert_eq!(removed["entries"], listed["entries"]);
    assert!(!stage.exists() && !Path::new(published).exists());
    assert!(keep_file.is_file() && keyless.is_dir());
    assert!(outside.join("manifest.json").is_file());

    let missing = simforge()
        .args(["clean", "-y"])
        .arg(dir.path().join("missing"))
        .output()
        .expect("clean a missing root");
    assert!(missing.status.success());
    let missing: Value = serde_json::from_slice(&missing.stdout).expect("parse clean result");
    assert_eq!(missing["entries"], serde_json::json!([]));

    let not_directory = simforge()
        .arg("clean")
        .arg(&keep_file)
        .output()
        .expect("reject a file root");
    assert_eq!(not_directory.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&not_directory.stderr).contains("not a directory"));
}

/// Lists `root` through a new symlink at `linked` and expects the same entries under the link.
#[cfg(unix)]
fn assert_clean_lists_through_symlinked_root(root: &Path, linked: &Path, listed: &Value) {
    unix_fs::symlink(root, linked).expect("create root symlink");
    let output = simforge()
        .arg("clean")
        .arg(linked)
        .output()
        .expect("list through a symlinked root");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let through_link: Value =
        serde_json::from_slice(&output.stdout).expect("parse symlinked-root listing");
    let (root, linked) = (root.display().to_string(), linked.display().to_string());
    let paths = |report: &Value| -> Vec<String> {
        report["entries"]
            .as_array()
            .expect("entry list")
            .iter()
            .map(|entry| entry["path"].as_str().expect("entry path").to_owned())
            .collect()
    };
    let relinked: Vec<String> = paths(listed)
        .iter()
        .map(|path| path.replacen(&root, &linked, 1))
        .collect();
    assert_eq!(
        paths(&through_link),
        relinked,
        "a symlinked root lists the same entries under the link"
    );
    assert_eq!(
        through_link["bytes"], listed["bytes"],
        "a symlinked root reports the same total bytes"
    );
}

#[test]
fn max_artifact_bytes_bounds_generate_and_batch() {
    let dir = tempdir().expect("create temporary directory for CLI test");
    let recipe_path = dir.path().join("cube.json");
    fs::write(&recipe_path, include_str!("../examples/cube.json")).expect("write CLI test fixture");
    let batch_path = dir.path().join("batch.json");
    fs::write(&batch_path, include_str!("../examples/batch.json")).expect("write batch fixture");

    for (command, input) in [("generate", &recipe_path), ("batch", &batch_path)] {
        let out = dir.path().join(format!("{command}-bounded"));
        let bounded = simforge()
            .arg(command)
            .arg(input)
            .arg("--out")
            .arg(&out)
            .args(["--max-artifact-bytes", "16"])
            .output()
            .expect("run bounded generation command");
        assert_eq!(bounded.status.code(), Some(2), "{command}");
        assert_eq!(bounded.stdout, Vec::<u8>::new(), "{command}");
        // The native exporter or the engine, whichever sees the bytes first, names the limit.
        let stderr = String::from_utf8_lossy(&bounded.stderr);
        assert!(
            stderr.contains("byte limit") && stderr.trim_end().ends_with(" 16"),
            "{command}: {stderr}"
        );

        let raised = simforge()
            .arg(command)
            .arg(input)
            .arg("--out")
            .arg(&out)
            .args(["--max-artifact-bytes", "8589934592"])
            .output()
            .expect("run raised-bound generation command");
        assert!(
            raised.status.success(),
            "{command}: {}",
            String::from_utf8_lossy(&raised.stderr)
        );
        let records: Value = serde_json::from_slice(&raised.stdout).expect("parse CLI JSON output");
        assert_ne!(
            records.as_array().expect("record list").len(),
            0,
            "{command}"
        );
    }
}

#[test]
fn worker_timeout_must_be_positive_on_every_generation_command() {
    let dir = tempdir().expect("create temporary directory for CLI test");
    let recipe_path = dir.path().join("cube.json");
    fs::write(&recipe_path, include_str!("../examples/cube.json")).expect("write CLI test fixture");
    let batch_path = dir.path().join("batch.json");
    fs::write(&batch_path, include_str!("../examples/batch.json")).expect("write batch fixture");
    let out = dir.path().join("out");

    for command in [
        vec!["generate", recipe_path.to_str().expect("UTF-8 path")],
        vec!["batch", batch_path.to_str().expect("UTF-8 path")],
        vec!["catalog", "generate", "missing-catalog.json", "asset"],
    ] {
        let rejected = simforge()
            .args(&command)
            .arg("--out")
            .arg(&out)
            .args(["--worker-timeout", "0"])
            .output()
            .expect("run generation command with a zero worker timeout");
        assert_eq!(rejected.status.code(), Some(2), "{command:?}");
        assert_eq!(rejected.stdout, Vec::<u8>::new(), "{command:?}");
        let stderr = String::from_utf8_lossy(&rejected.stderr);
        assert!(stderr.contains("--worker-timeout"), "{command:?}: {stderr}");
    }

    // Native generation has no worker, so any positive deadline is accepted and unused.
    for command in [
        vec!["generate", recipe_path.to_str().expect("UTF-8 path")],
        vec!["batch", batch_path.to_str().expect("UTF-8 path")],
    ] {
        let accepted = simforge()
            .args(&command)
            .arg("--out")
            .arg(&out)
            .args(["--worker-timeout", "1"])
            .output()
            .expect("run generation command with a short worker timeout");
        assert!(
            accepted.status.success(),
            "{command:?}: {}",
            String::from_utf8_lossy(&accepted.stderr)
        );
    }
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

fn run_cli(args: &[&str]) -> (bool, Value, String) {
    let output = simforge().args(args).output().expect("run simforge");
    (
        output.status.success(),
        serde_json::from_slice(&output.stdout).unwrap_or(Value::Null),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn inspect_reads_a_recipe_that_fills_the_recipe_cap_exactly() {
    let dir = tempdir().expect("create temporary directory for CLI test");
    let path = dir.path().join("padded.json");
    let recipe = include_str!("../examples/cube.json").trim_end();
    // Leading padding: a reader that drops the last byte loses the closing brace.
    let mut padded = " ".repeat(1024 * 1024 - recipe.len());
    padded.push_str(recipe);
    assert_eq!(padded.len(), 1024 * 1024, "fixture fills the 1 MiB cap");
    fs::write(&path, &padded).expect("write padded recipe");
    let path = path.to_str().expect("temporary CLI path is valid UTF-8");

    let (ok, value, stderr) = run_cli(&["inspect", path]);
    assert!(ok, "{stderr}");
    assert_eq!(value["type"], "recipe", "a recipe at the cap is a recipe");
    let (ok, value, stderr) = run_cli(&["validate", path]);
    assert!(ok, "{stderr}");
    assert_eq!(value["valid"], true, "a recipe at the cap validates");
}

#[test]
fn inspect_reads_a_document_with_only_a_recipe_hash_as_a_recipe() {
    let dir = tempdir().expect("create temporary directory for CLI test");
    let path = dir.path().join("half.json");
    let mut recipe: Value =
        serde_json::from_str(include_str!("../examples/cube.json")).expect("parse example");
    recipe["recipe_hash"] = Value::String("0".repeat(64));
    fs::write(&path, recipe.to_string()).expect("write fixture");

    let (ok, _, stderr) = run_cli(&[
        "inspect",
        path.to_str().expect("temporary CLI path is valid UTF-8"),
    ]);
    assert!(!ok, "a recipe has no recipe_hash field");
    assert!(
        stderr.contains("unknown field `recipe_hash`"),
        "rejected as a recipe, not as a manifest: {stderr}"
    );
}

#[test]
fn the_variant_limit_itself_is_an_accepted_count() {
    let dir = tempdir().expect("create temporary directory for CLI test");
    let path = dir.path().join("unknown.json");
    let mut recipe: Value =
        serde_json::from_str(include_str!("../examples/cube.json")).expect("parse example");
    recipe["generator"] = Value::String("absent".into());
    fs::write(&path, recipe.to_string()).expect("write fixture");
    let path = path.to_str().expect("temporary CLI path is valid UTF-8");
    let out = dir.path().join("out");
    let out = out.to_str().expect("temporary CLI path is valid UTF-8");

    // An unknown generator fails before any variant is generated, so the count is only
    // checked against the limit.
    let (ok, _, at_limit) = run_cli(&["generate", path, "--out", out, "--count", "10000"]);
    assert!(!ok, "the generator does not exist");
    assert!(
        at_limit.contains("absent") && !at_limit.contains("count exceeds"),
        "10000 variants pass the count check: {at_limit}"
    );
    let (ok, _, over_limit) = run_cli(&["generate", path, "--out", out, "--count", "10001"]);
    assert!(!ok, "one more than the limit is rejected");
    assert!(
        over_limit.contains("count exceeds CLI limit of 10000"),
        "{over_limit}"
    );
}

#[test]
fn generators_lists_the_native_generator_and_its_formats() {
    let (ok, value, stderr) = run_cli(&["generators"]);
    assert!(ok, "{stderr}");
    let generators = value.as_array().expect("generators is an array");
    assert_eq!(generators.len(), 1, "the portable build has one generator");
    assert_eq!(generators[0]["id"], "native");
    assert_eq!(
        generators[0]["formats"],
        serde_json::json!(["obj", "stl", "ply", "glb", "gltf", "sdf"])
    );
}

#[test]
fn the_portable_build_provides_no_generator_beyond_native() {
    let mut engine = Engine::new();
    let provided = NativeOnly
        .register(&mut engine, "absent", DEFAULT_WORKER_TIMEOUT)
        .expect("an unknown generator is not an error for the backend hook");
    assert!(!provided, "the portable build registers nothing itself");
    let blender = NativeOnly
        .register(&mut engine, "blender", DEFAULT_WORKER_TIMEOUT)
        .expect_err("the Blender generator is named in the error");
    assert!(
        blender.to_string().contains("crates/simforge_blender"),
        "{blender}"
    );
}

#[cfg(unix)]
#[test]
fn clean_never_touches_directories_the_engine_did_not_name() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let dir = tempdir().expect("create temporary directory for CLI test");
    let root = dir.path().join("out");
    let foreign = [
        root.join("notes"),
        root.join("z".repeat(64)),
        root.join(OsStr::from_bytes(b"\xff\xfe-not-utf8")),
    ];
    for path in &foreign {
        fs::create_dir_all(path).expect("create foreign directory");
        // A manifest makes each look like a publication in every way but its name.
        fs::write(path.join("manifest.json"), "{}").expect("write foreign manifest");
    }

    let (ok, value, stderr) = run_cli(&[
        "clean",
        root.to_str().expect("temporary CLI path is valid UTF-8"),
        "--yes",
    ]);
    assert!(ok, "{stderr}");
    assert_eq!(
        value["entries"],
        serde_json::json!([]),
        "nothing is engine-owned"
    );
    assert_eq!(value["bytes"], 0, "nothing is counted");
    for path in &foreign {
        assert!(
            path.join("manifest.json").is_file(),
            "{} survives clean --yes",
            path.display()
        );
    }
}
