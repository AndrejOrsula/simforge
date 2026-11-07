#!/usr/bin/env python3
"""Run each ignored Blender test in its own process and require real execution."""

import json
import os
from pathlib import Path
import re
import subprocess
import sys


timeout = int(os.environ.get("SIMFORGE_BLENDER_LIVE_TIMEOUT", "300"))
if timeout < 1:
    raise SystemExit("SIMFORGE_BLENDER_LIVE_TIMEOUT must be positive")
repo_root = Path(__file__).resolve().parents[1]

metadata = subprocess.run(
    [
        "cargo",
        "metadata",
        "--manifest-path",
        str(repo_root / "crates/simforge_blender/Cargo.toml"),
        "--offline",
        "--locked",
        "--no-deps",
        "--format-version=1",
    ],
    check=True,
    cwd=repo_root,
    capture_output=True,
    text=True,
    timeout=timeout,
)
package_ids = {
    package["id"]
    for package in json.loads(metadata.stdout)["packages"]
    if package["name"] == "simforge_blender"
}
if len(package_ids) != 1:
    raise SystemExit("Expected exactly one simforge_blender package in Cargo metadata")

build = subprocess.run(
    [
        "cargo",
        "test",
        "--manifest-path",
        str(repo_root / "crates/simforge_blender/Cargo.toml"),
        "--offline",
        "--locked",
        "-p",
        "simforge_blender",
        "--no-run",
        "--message-format=json",
    ],
    check=False,
    cwd=repo_root,
    capture_output=True,
    text=True,
    timeout=timeout,
)
if build.returncode != 0:
    sys.stderr.write(build.stderr)
    raise SystemExit(build.returncode)

executables = []
for line in build.stdout.splitlines():
    try:
        message = json.loads(line)
    except json.JSONDecodeError:
        continue
    if message.get("reason") != "compiler-artifact":
        continue
    target = message.get("target", {})
    if (
        message.get("package_id") in package_ids
        # A test harness, not the package's own binary: Cargo also builds `simforge`
        # for the integration tests and reports it with `target.test` set.
        and message.get("profile", {}).get("test")
        and message.get("executable")
    ):
        executables.append((target["name"], message["executable"]))

tests = []
for target_name, executable in sorted(set(executables)):
    listing = subprocess.run(
        [executable, "--list", "--ignored"],
        check=False,
        capture_output=True,
        text=True,
        timeout=timeout,
    )
    if listing.returncode != 0:
        sys.stderr.write(listing.stderr)
        raise SystemExit(listing.returncode)
    for line in listing.stdout.splitlines():
        name, separator, kind = line.partition(": ")
        if separator and kind == "test":
            tests.append((target_name, name, executable))

if not tests:
    raise SystemExit("No ignored Blender runtime tests were selected; refusing a vacuous pass")

test_filter = os.environ.get("SIMFORGE_BLENDER_TEST_FILTER", "")
if test_filter:
    tests = [
        test
        for test in tests
        if test_filter in f"{test[0]}::{test[1]}"
    ]
    if not tests:
        raise SystemExit(
            f"SIMFORGE_BLENDER_TEST_FILTER={test_filter!r} matched no ignored Blender tests; refusing a vacuous pass"
        )
    print(f"Filter {test_filter!r} selected {len(tests)} ignored Blender test(s).", flush=True)

failures = []
results = os.environ.get("SIMFORGE_LIVE_OUTPUT")
log_root = Path(results) / "live-tests" if results else None
if log_root:
    log_root.mkdir(parents=True, exist_ok=True)
for target_name, name, executable in tests:
    print(f"Running {target_name}::{name}", flush=True)
    try:
        result = subprocess.run(
            [executable, "--ignored", "--exact", name, "--test-threads=1"],
            capture_output=True,
            text=True,
            timeout=timeout,
        )
    except subprocess.TimeoutExpired:
        failures.append(f"{target_name}::{name}: timed out after {timeout}s")
        continue
    output = result.stdout + result.stderr
    if log_root:
        log_name = re.sub(r"[^a-zA-Z0-9_-]", "_", f"{target_name}__{name}")
        (log_root / f"{log_name}.log").write_text(output)
    print(output, end="", flush=True)
    if result.returncode != 0:
        failures.append(f"{target_name}::{name}: exit {result.returncode}")
        continue
    # Native Blender logging can interrupt libtest's `test ... ok` line.
    # Require the selected name and the exact executed-pass summary instead.
    if not re.search(rf"^test\s+{re.escape(name)}\s+\.\.\.", result.stdout, re.MULTILINE):
        failures.append(f"{target_name}::{name}: selected test name was not reported")
        continue
    if not re.search(r"^test result: ok\. 1 passed; 0 failed; 0 ignored;", output, re.MULTILINE):
        failures.append(f"{target_name}::{name}: did not run exactly once")

print(f"Ran {len(tests)} ignored Blender runtime test(s).", flush=True)
if failures:
    raise SystemExit("\n".join(failures))
