#!/usr/bin/env python3
"""Cross-interface native analyze, generate, and verify smoke.

Run from an installed simforge Python environment with a built CLI:
    python scripts/native_workflow_smoke.py /path/to/simforge /owned/new/output-dir

The output directory must not already exist. The smoke uses the repository's
bounded asymmetric fixture and writes all generated and corrupted copies below
that directory. Hash comparisons establish interface parity and integrity
against manifest claims; they do not decode or semantically validate formats.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib
import json
import shutil
import subprocess
import sys
import sysconfig
from pathlib import Path
from typing import Any

simforge: Any = None

FORMATS = ("obj", "ply", "stl", "gltf", "glb", "sdf")
SEED = 41
MAX_BYTES = 4_294_967_296
FIXTURE = Path(__file__).resolve().parents[1] / "crates/simforge/tests/fixtures/asymmetric.json"


class SmokeFailure(RuntimeError):
    """A smoke expectation did not hold."""


def require(condition: bool, message: str) -> None:
    if not condition:
        raise SmokeFailure(message)


def run_cli(cli: Path, *arguments: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [str(cli), *arguments], capture_output=True, text=True, check=False
    )


def json_output(result: subprocess.CompletedProcess[str], operation: str) -> Any:
    require(result.returncode == 0, f"CLI {operation} failed ({result.returncode}): {result.stderr.strip()}")
    try:
        return json.loads(result.stdout)
    except json.JSONDecodeError as error:
        raise SmokeFailure(f"CLI {operation} returned invalid JSON: {error}") from error


def digest_tree(root: Path) -> dict[str, str]:
    return {
        item.relative_to(root).as_posix(): hashlib.blake2b(item.read_bytes(), digest_size=32).hexdigest()
        for item in sorted(root.rglob("*"))
        if item.is_file()
    }


def artifact_digests(directory: Path, manifest: dict[str, Any]) -> dict[tuple[str, str], str]:
    records = manifest.get("artifacts")
    require(isinstance(records, list), "generation manifest has no artifact list")
    result: dict[tuple[str, str], str] = {}
    for item in records:
        fmt, relative = item.get("format"), item.get("path")
        require(isinstance(fmt, str) and isinstance(relative, str), f"invalid artifact record: {item!r}")
        path = directory / relative
        require(path.is_file(), f"generated artifact missing: {path}")
        digest = item.get("blake3")
        require(isinstance(digest, str) and len(digest) == 64,
                f"manifest lacks a BLAKE3 digest: {path}")
        require(item.get("bytes") == path.stat().st_size, f"manifest byte count mismatch: {path}")
        key = (fmt, relative)
        require(key not in result, f"duplicate artifact record: {key}")
        result[key] = digest
    return result


def generation_record(records: Any, label: str) -> tuple[Path, dict[str, Any]]:
    require(isinstance(records, list) and len(records) == 1, f"{label} expected one generation record")
    record = records[0]
    require(isinstance(record, dict), f"{label} generation record is not an object")
    directory = Path(record["directory"])
    manifest = record.get("manifest")
    require(isinstance(manifest, dict), f"{label} generation record lacks manifest")
    return directory, manifest


def verify_cli(cli: Path, directory: Path) -> dict[str, Any]:
    args = ["verify", str(directory)]
    for fmt in FORMATS:
        args.extend(("--format", fmt))
    args.extend(("--max-bytes", str(MAX_BYTES)))
    return json_output(run_cli(cli, *args), "verify")


def expect_cli_rejection(cli: Path, directory: Path, label: str) -> None:
    result = run_cli(cli, "verify", str(directory))
    require(result.returncode == 2,
            f"CLI verify returned {result.returncode} for {label} output; expected exit 2")
    require("cache error:" in result.stderr.lower(),
            f"CLI verify did not report a cache error for {label} output: {result.stderr.strip()}")


def expect_python_rejection(directory: Path, label: str) -> None:
    try:
        simforge.verify_artifacts(directory)
    except simforge.CacheError:
        return
    raise SmokeFailure(f"Python verify accepted {label} artifact output")


def package_provenance() -> dict[str, str]:
    package_file = Path(simforge.__file__).resolve()
    extension = importlib.import_module("simforge._simforge")
    extension_file = Path(extension.__file__).resolve()
    site_packages = {
        Path(value).resolve()
        for key, value in sysconfig.get_paths().items()
        if key in {"purelib", "platlib"} and value
    }
    require(any(package_file.is_relative_to(root) for root in site_packages),
            f"simforge package is outside this interpreter's site-packages: {package_file}")
    require(any(extension_file.is_relative_to(root) for root in site_packages),
            f"simforge extension is outside this interpreter's site-packages: {extension_file}")
    return {
        "package": str(package_file),
        "extension": str(extension_file),
        "site_packages": ",".join(sorted(str(root) for root in site_packages)),
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cli", type=Path, help="built simforge CLI executable")
    parser.add_argument("output_dir", type=Path, help="new directory for all smoke outputs")
    args = parser.parse_args()

    global simforge
    import simforge as simforge_module

    simforge = simforge_module
    provenance = package_provenance()
    cli = args.cli.resolve()
    output = args.output_dir.resolve()
    require(cli.is_file(), f"CLI executable not found: {cli}")
    require(FIXTURE.is_file(), f"asymmetric recipe fixture not found: {FIXTURE}")
    try:
        output.mkdir(parents=True, exist_ok=False)
    except FileExistsError as error:
        raise SmokeFailure(f"output directory already exists; choose a fresh owned path: {output}") from error

    recipe = json.loads(FIXTURE.read_text(encoding="utf-8"))
    require(recipe.get("generator") == "native" and len(recipe.get("objects", [])) == 2,
            "asymmetric fixture no longer has the expected native two-object shape")
    recipe_hash = simforge.validate_recipe(recipe)["recipe_hash"]

    before_analysis = digest_tree(output)
    py_analysis = simforge.analyze_recipe(recipe, seed=SEED)
    cli_analysis = json_output(
        run_cli(cli, "analyze", str(FIXTURE), "--seed", str(SEED)), "analyze"
    )
    require(cli_analysis == py_analysis, "CLI and Python analysis reports differ")
    require(py_analysis.get("schema_version") == 1, "analysis schema version is not 1")
    require(py_analysis.get("recipe_hash") == recipe_hash, "analysis recipe hash differs from validated recipe")
    require(py_analysis.get("seed") == SEED, "analysis seed mismatch")
    require(py_analysis.get("generator", {}).get("id") == "native", "analysis generator is not native")
    expected_metrics = {
        "objects": 2,
        "vertices": 16,
        "triangles": 24,
        "bounds": {"min": [-3.5, -1.5, -5.0], "max": [2.0, 4.0, 4.75]},
    }
    require(py_analysis.get("metrics") == expected_metrics,
            f"asymmetric fixture metrics differ from expected geometry: {py_analysis.get('metrics')!r}")
    require(digest_tree(output) == before_analysis, "analyze wrote or changed output files")

    cli_root = output / "cli-generated"
    py_root = output / "python-generated"
    cli_args = ["generate", str(FIXTURE), "--out", str(cli_root), "--seed", str(SEED), "--no-cache"]
    for fmt in FORMATS:
        cli_args.extend(("--format", fmt))
    cli_generated = json_output(run_cli(cli, *cli_args), "generate")
    py_generated = simforge.generate(
        recipe, py_root, formats=list(FORMATS), seed=SEED, count=1, use_cache=False
    )
    cli_directory, cli_manifest = generation_record(cli_generated, "CLI")
    py_directory, py_manifest = generation_record(py_generated, "Python")
    if not cli_directory.is_absolute():
        cli_directory = (Path.cwd() / cli_directory).resolve()
    if not py_directory.is_absolute():
        py_directory = (Path.cwd() / py_directory).resolve()

    require(cli_manifest.get("recipe_hash") == recipe_hash, "CLI generated recipe hash mismatch")
    require(py_manifest.get("recipe_hash") == recipe_hash, "Python generated recipe hash mismatch")
    require(cli_manifest.get("seed") == SEED and py_manifest.get("seed") == SEED, "generated seed mismatch")
    require(cli_manifest.get("metrics") == py_manifest.get("metrics"), "CLI and Python generation metrics differ")
    require(cli_manifest.get("metrics") == py_analysis.get("metrics"), "analysis metrics differ from generated metrics")
    require(cli_manifest.get("generator") == py_manifest.get("generator"), "CLI and Python generator identities differ")

    cli_digests = artifact_digests(cli_directory, cli_manifest)
    py_digests = artifact_digests(py_directory, py_manifest)
    require(cli_digests == py_digests, "CLI and Python artifact paths or digests differ")
    require({fmt for fmt, _ in cli_digests} == set(FORMATS), "generated outputs do not cover all six requested formats")

    cli_before_verify = digest_tree(cli_directory)
    py_before_verify = digest_tree(py_directory)
    cli_verified = verify_cli(cli, cli_directory)
    py_verified = simforge.verify_artifacts(py_directory, formats=list(FORMATS), max_bytes=MAX_BYTES)
    require(cli_verified.get("schema_version") == 1 and py_verified.get("schema_version") == 1,
            "verification schema version is not 1")
    require(cli_verified.get("manifest") == cli_manifest and py_verified.get("manifest") == py_manifest,
            "verification report manifest differs from generation manifest")
    require(cli_verified.get("total_bytes") == py_verified.get("total_bytes"), "verification byte totals differ")
    # Sidecars belong to formats too, so count every manifest entry.
    expected_bytes = sum(item["bytes"] for item in cli_manifest["artifacts"])
    require(cli_verified.get("total_bytes") == expected_bytes, "verification total bytes mismatch")
    require(digest_tree(cli_directory) == cli_before_verify, "CLI verify mutated its generated output")
    require(digest_tree(py_directory) == py_before_verify, "Python verify mutated its generated output")

    changed_copy = output / "corrupt-changed"
    missing_copy = output / "corrupt-missing"
    shutil.copytree(cli_directory, changed_copy)
    shutil.copytree(py_directory, missing_copy)
    changed_entry = next(item for item in cli_manifest["artifacts"] if item["format"] == "obj")
    changed_file = changed_copy / changed_entry["path"]
    changed_file.write_bytes(changed_file.read_bytes() + b"\ncorruption\n")
    missing_entry = next(item for item in py_manifest["artifacts"] if item["format"] == "stl")
    (missing_copy / missing_entry["path"]).unlink()
    expect_cli_rejection(cli, changed_copy, "changed")
    expect_python_rejection(changed_copy, "changed")
    expect_cli_rejection(cli, missing_copy, "missing")
    expect_python_rejection(missing_copy, "missing")

    print(json.dumps({
        "result": "passed",
        "fixture": str(FIXTURE),
        "recipe_hash": recipe_hash,
        "seed": SEED,
        "formats": list(FORMATS),
        "generator": cli_manifest["generator"],
        "metrics": py_analysis["metrics"],
        "artifact_count": len(cli_manifest["artifacts"]),
        "artifact_digests_compared": len(cli_digests),
        "total_bytes": expected_bytes,
        "analysis_and_verification_nonmutating": True,
        "corruption_checks": {"changed_cli": "rejected", "missing_python": "rejected"},
        "output_dir": str(output),
        "python_provenance": provenance,
        "semantic_format_validation": "not performed; digest parity and manifest integrity only",
    }, indent=2, sort_keys=True))
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as error:
        print(json.dumps({"result": "failed", "error": str(error)}, sort_keys=True), file=sys.stderr)
        raise SystemExit(1)
