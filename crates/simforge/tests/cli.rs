//! The portable CLI's commands, input bounds, error contract and `clean` behavior.

use std::fs;
#[cfg(unix)]
use std::os::unix::fs as unix_fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;
use simforge::Engine;
use simforge::cli::{Backends, DEFAULT_WORKER_TIMEOUT, NativeOnly};
use tempfile::tempdir;

fn simforge() -> Command {
    Command::new(env!("CARGO_BIN_EXE_simforge"))
}

#[track_caller]
fn run_json(command: &mut Command) -> Value {
    let output = command
        .output()
        .unwrap_or_else(|error| panic!("could not run {command:?}: {error}"));
    assert!(
        output.status.success(),
        "{command:?} failed with {}: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "{command:?} returned invalid JSON ({error})\nstderr: {}\nstdout: {}",
            String::from_utf8_lossy(&output.stderr),
            String::from_utf8_lossy(&output.stdout)
        )
    })
}

#[track_caller]
fn assert_cli_error(output: &Output, expected: &str) {
    assert_eq!(output.status.code(), Some(2), "CLI error exit status");
    assert_eq!(
        output.stdout,
        Vec::<u8>::new(),
        "CLI errors leave stdout empty"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(expected),
        "expected {expected:?} in {stderr:?}"
    );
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
    assert_cli_error(&uppercase, "invalid value 'GLB'");
    let stderr = String::from_utf8_lossy(&uppercase.stderr);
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

    assert_cli_error(
        &output,
        missing_path
            .to_str()
            .expect("temporary recipe path is UTF-8"),
    );
}

#[test]
fn example_validate_and_generate_emit_json_and_real_artifact() {
    let dir = tempdir().expect("create temporary directory for CLI workflow test");
    let recipe_path = dir.path().join("cube.json");
    let recipe = run_json(simforge().args(["example", "cube"]));
    fs::write(
        &recipe_path,
        serde_json::to_vec(&recipe).expect("serialize cube recipe JSON"),
    )
    .expect("write cube recipe fixture");

    let validated = run_json(simforge().arg("validate").arg(&recipe_path));
    assert!(
        validated["valid"]
            .as_bool()
            .expect("validation report contains a boolean valid field")
    );

    let terrain = simforge()
        .args(["example", "terrain"])
        .output()
        .expect("run terrain example");
    assert!(
        terrain.status.success(),
        "{}",
        String::from_utf8_lossy(&terrain.stderr)
    );
    let terrain_path = dir.path().join("terrain.json");
    fs::write(&terrain_path, terrain.stdout).expect("write terrain recipe fixture");
    let terrain_validation = run_json(simforge().arg("validate").arg(&terrain_path));
    assert_eq!(
        terrain_validation["valid"], true,
        "terrain example validates as printed"
    );

    let output_root = dir.path().join("out");
    let records = run_json(
        simforge()
            .arg("gen")
            .arg(&recipe_path)
            .arg("--out")
            .arg(&output_root)
            .args(["--seed", "17"]),
    );
    let published_dir = assert_glb_artifact(&output_root, &records);

    let cached = run_json(
        simforge()
            .arg("generate")
            .arg(&recipe_path)
            .arg("--out")
            .arg(&output_root)
            .args(["--seed", "17"]),
    );
    assert_eq!(
        cached[0]["cache_hit"], true,
        "cached repeat should report a cache hit"
    );

    let uncached = run_json(
        simforge()
            .arg("generate")
            .arg(&recipe_path)
            .arg("--out")
            .arg(&output_root)
            .args(["--seed", "17", "--no-cache"]),
    );
    assert_eq!(
        uncached[0]["cache_hit"], false,
        "--no-cache should skip cached outputs"
    );

    let inspected = run_json(simforge().arg("inspect").arg(&published_dir));
    assert_eq!(inspected["type"], "manifest");
}

#[track_caller]
fn assert_glb_artifact(output_root: &Path, records: &Value) -> PathBuf {
    let directory = output_root.join(
        records[0]["directory"]
            .as_str()
            .expect("JSON path field is a string"),
    );
    let artifacts = records[0]["manifest"]["artifacts"]
        .as_array()
        .expect("manifest artifacts field is an array");
    assert_eq!(artifacts.len(), 1, "default generation writes one GLB");
    assert_eq!(artifacts[0]["format"], "glb", "default artifact format");
    let artifact = directory.join(
        artifacts[0]["path"]
            .as_str()
            .expect("artifact path is a string"),
    );
    assert!(
        artifact.is_file(),
        "missing generated artifact: {}",
        artifact.display()
    );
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
        glb.len(),
        "GLB header length"
    );
    assert_eq!(
        artifacts[0]["bytes"],
        serde_json::json!(glb.len()),
        "manifest byte count"
    );
    directory
}

#[test]
fn generation_handles_zero_count_overflow_and_invalid_recipe() {
    let dir = tempdir().expect("create temporary directory for CLI test");
    let recipe_path = dir.path().join("cube.json");
    fs::write(&recipe_path, include_str!("../examples/cube.json")).expect("write CLI test fixture");

    let zero_root = dir.path().join("zero");
    let zero = run_json(
        simforge()
            .arg("generate")
            .arg(&recipe_path)
            .arg("--out")
            .arg(&zero_root)
            .args(["--count", "0"]),
    );
    assert_eq!(zero, serde_json::json!([]));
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
    assert_cli_error(&overflow, "overflows");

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
    assert_cli_error(&too_many, "count exceeds");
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
    assert_cli_error(&invalid, "invalid recipe");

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
    assert_cli_error(&oversized, "byte limit");
}

#[cfg(unix)]
#[test]
fn clean_lists_then_removes_only_engine_owned_entries() {
    let dir = tempdir().expect("create temporary directory for CLI test");
    let recipe_path = dir.path().join("cube.json");
    fs::write(&recipe_path, include_str!("../examples/cube.json")).expect("write CLI test fixture");
    let root = dir.path().join("out");
    let records = run_json(
        simforge()
            .arg("generate")
            .arg(&recipe_path)
            .arg("--out")
            .arg(&root),
    );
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

    let listed = run_json(simforge().arg("clean").arg(&root));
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

    let removed = run_json(simforge().args(["clean", "--yes"]).arg(&root));
    assert_eq!(removed["removed"], true);
    assert_eq!(removed["entries"], listed["entries"]);
    assert!(!stage.exists() && !Path::new(published).exists());
    assert!(keep_file.is_file() && keyless.is_dir());
    assert!(outside.join("manifest.json").is_file());

    let missing = run_json(
        simforge()
            .args(["clean", "-y"])
            .arg(dir.path().join("missing")),
    );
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
    let through_link = run_json(simforge().arg("clean").arg(linked));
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

        let records = run_json(
            simforge()
                .arg(command)
                .arg(input)
                .arg("--out")
                .arg(&out)
                .args(["--max-artifact-bytes", "8589934592"]),
        );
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

#[test]
fn verify_checks_real_artifacts_and_reports_manifest_failures() {
    let dir = tempdir().expect("create temporary directory for CLI test");
    let recipe_path = dir.path().join("cube.data");
    fs::write(&recipe_path, include_str!("../examples/cube.json")).expect("write CLI test fixture");
    let output_root = dir.path().join("out");
    let record = run_json(
        simforge()
            .arg("generate")
            .arg(&recipe_path)
            .arg("--out")
            .arg(&output_root)
            .arg("--no-cache"),
    );
    let directory = output_root.join(
        record[0]["directory"]
            .as_str()
            .expect("JSON path field is a string"),
    );
    let report = run_json(
        simforge()
            .arg("verify")
            .arg(&directory)
            .args(["--format", "glb"]),
    );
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
    assert_cli_error(&over_limit, "byte limit");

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
    assert_cli_error(&corrupt, "digest");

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
    assert_cli_error(&missing, "artifact");
}

#[test]
fn analyze_matches_generated_hash_seed_and_metrics_and_rejects_invalid_input() {
    let dir = tempdir().expect("create temporary directory for CLI test");
    let recipe_path = dir.path().join("cube.json");
    fs::write(&recipe_path, include_str!("../examples/cube.json")).expect("write CLI test fixture");
    let analysis = run_json(
        simforge()
            .arg("analyze")
            .arg(&recipe_path)
            .args(["--seed", "41"]),
    );
    assert!(!dir.path().join("out").exists());

    let records = run_json(
        simforge()
            .arg("generate")
            .arg(&recipe_path)
            .arg("--out")
            .arg(dir.path().join("out"))
            .args(["--seed", "41", "--no-cache"]),
    );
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
    assert_cli_error(&invalid, "invalid recipe");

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
    assert_cli_error(&missing, "failed to inspect input");
}

#[test]
fn inspect_uses_manifest_cap_without_raising_recipe_cap() {
    let dir = tempdir().expect("create temporary directory for CLI test");
    let recipe_path = dir.path().join("cube.json");
    fs::write(&recipe_path, include_str!("../examples/cube.json")).expect("write CLI test fixture");
    let output_root = dir.path().join("out");
    let records = run_json(
        simforge()
            .arg("generate")
            .arg(&recipe_path)
            .arg("--out")
            .arg(&output_root)
            .arg("--no-cache"),
    );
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
    let large_manifest = run_json(simforge().arg("inspect").arg(&manifest_path));
    assert_eq!(large_manifest["type"], "manifest");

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
    assert_cli_error(&oversized_manifest, "byte limit");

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
    assert_cli_error(&oversized_recipe, "not a valid manifest");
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
    let value = run_json(simforge().arg("inspect").arg(&path));
    assert_eq!(value["type"], "recipe", "a recipe at the cap is a recipe");
    let value = run_json(simforge().arg("validate").arg(&path));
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

    let output = simforge()
        .arg("inspect")
        .arg(&path)
        .output()
        .expect("inspect a recipe with only recipe_hash");
    assert_eq!(output.status.code(), Some(2), "inspect {path:?}");
    assert_eq!(output.stdout, Vec::<u8>::new(), "inspect {path:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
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
    let out = dir.path().join("out");

    // An unknown generator fails before any variant is generated, so the count is only
    // checked against the limit.
    let at_limit = simforge()
        .arg("generate")
        .arg(&path)
        .arg("--out")
        .arg(&out)
        .args(["--count", "10000"])
        .output()
        .expect("generate with count at the CLI limit");
    assert_eq!(at_limit.status.code(), Some(2), "count at limit");
    assert_eq!(at_limit.stdout, Vec::<u8>::new(), "count at limit");
    let at_limit = String::from_utf8_lossy(&at_limit.stderr);
    assert!(
        at_limit.contains("absent") && !at_limit.contains("count exceeds"),
        "10000 variants pass the count check: {at_limit}"
    );
    let over_limit = simforge()
        .arg("generate")
        .arg(&path)
        .arg("--out")
        .arg(&out)
        .args(["--count", "10001"])
        .output()
        .expect("generate one above the CLI limit");
    assert_eq!(over_limit.status.code(), Some(2), "count over limit");
    assert_eq!(over_limit.stdout, Vec::<u8>::new(), "count over limit");
    let over_limit = String::from_utf8_lossy(&over_limit.stderr);
    assert!(
        over_limit.contains("count exceeds CLI limit of 10000"),
        "{over_limit}"
    );
}

#[test]
fn generators_lists_the_native_generator_and_its_formats() {
    let value = run_json(simforge().arg("generators"));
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

    let value = run_json(simforge().arg("clean").arg(&root).arg("--yes"));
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
