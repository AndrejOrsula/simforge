#!/usr/bin/env python3
"""Exercise the feature-enabled CLI and isolated Blender worker end to end."""

import json
import os
from pathlib import Path
import subprocess
import time


repo_root = Path(__file__).resolve().parents[1]
live_root = Path(os.environ["SIMFORGE_LIVE_OUTPUT"])
timeout = int(os.environ.get("SIMFORGE_BLENDER_LIVE_TIMEOUT", "300"))
if timeout < 1:
    raise SystemExit("SIMFORGE_BLENDER_LIVE_TIMEOUT must be positive")
if not live_root.is_dir():
    raise SystemExit(f"SIMFORGE_LIVE_OUTPUT must be an existing directory: {live_root}")

cli = Path(os.environ.get("SIMFORGE_CLI", repo_root / "target/blender/debug/simforge"))
if not cli.is_file():
    raise SystemExit(f"feature-enabled SimForge CLI is missing: {cli}")


def run(args):
    result = subprocess.run(
        [str(cli), *map(str, args)],
        cwd=repo_root,
        capture_output=True,
        text=True,
        timeout=timeout,
    )
    if result.returncode != 0:
        raise RuntimeError(
            f"command failed ({result.returncode}): {args}\n{result.stdout}{result.stderr}"
        )
    return result


def expect_failure(args, expected):
    result = subprocess.run(
        [str(cli), *map(str, args)],
        cwd=repo_root,
        capture_output=True,
        text=True,
        timeout=timeout,
    )
    output = result.stdout + result.stderr
    if result.returncode == 0 or expected not in output:
        raise RuntimeError(
            f"expected failure containing {expected!r}; exit={result.returncode}\n{output}"
        )
    print(f"Rejected input as expected: {expected}", flush=True)


def read_prefix(path, size):
    with path.open("rb") as stream:
        return stream.read(size)


smoke_root = live_root / f"cli-smoke-{time.time_ns()}"
smoke_root.mkdir(parents=True, exist_ok=False)
recipe = json.loads((repo_root / "crates/simforge/examples/cube.json").read_text())
recipe["name"] = "isolated-cli-cube"
recipe["generator"] = "blender"
recipe_path = smoke_root / "cube-blender.json"
recipe_path.write_text(json.dumps(recipe, sort_keys=True, indent=2) + "\n")

version = run(["--version"]).stdout.strip()
if not version.startswith("simforge "):
    raise RuntimeError(f"unexpected CLI version output: {version!r}")
print(f"CLI: {version}", flush=True)

generators = json.loads(run(["generators"]).stdout)
blender = next((item for item in generators if item.get("id") == "blender"), None)
if blender is None or not blender.get("version", "").startswith("5.2.2+blr-0.2.0"):
    raise RuntimeError(f"feature-enabled CLI did not report the expected Blender generator: {generators}")
if blender.get("execution") != "isolated_process":
    raise RuntimeError(f"Blender CLI generator is not isolated: {blender}")

formats = ["--format", "glb", "--format", "blend", "--format", "sdf"]
output_root = smoke_root / "generated"
first = json.loads(run(["generate", recipe_path, "--out", output_root, *formats]).stdout)
if len(first) != 1 or first[0].get("cache_hit") is not False:
    raise RuntimeError(f"first generation did not publish one cache miss: {first}")
record = first[0]
directory = Path(record["directory"])
if not directory.is_absolute():
    directory = repo_root / directory
manifest = record["manifest"]
generator = manifest.get("generator", {})
if generator.get("id") != "blender" or not generator.get("version", "").startswith("5.2.2+blr-0.2.0"):
    raise RuntimeError(f"manifest has unexpected generator identity: {generator}")

artifacts = manifest.get("artifacts", [])
artifact_formats = {item.get("format") for item in artifacts}
if not {"glb", "blend", "sdf"}.issubset(artifact_formats):
    raise RuntimeError(f"requested outputs missing from manifest: {artifact_formats}")
artifact_paths = {}
for artifact in artifacts:
    path = directory / artifact["path"]
    if not path.is_file() or path.stat().st_size == 0:
        raise RuntimeError(f"missing or empty generated artifact: {path}")
    if path.stat().st_size != artifact.get("bytes"):
        raise RuntimeError(f"artifact size does not match its manifest entry: {path}")
    artifact_paths[(artifact.get("format"), path.suffix.lower())] = path

glb_path = artifact_paths.get(("glb", ".glb"))
blend_path = artifact_paths.get(("blend", ".blend"))
sdf_path = artifact_paths.get(("sdf", ".sdf"))
if glb_path is None or read_prefix(glb_path, 4) != b"glTF":
    raise RuntimeError("Blender GLB output has an invalid glTF header")
blend_header = b"" if blend_path is None else read_prefix(blend_path, 8)
blend_signatures = (b"BLENDER", b"\x1f\x8b", b"\x28\xb5\x2f\xfd")
if blend_path is None or not any(blend_header.startswith(signature) for signature in blend_signatures):
    raise RuntimeError("Blender project output has an unrecognized blend, gzip, or zstd signature")
sdf_prefix = b"" if sdf_path is None else read_prefix(sdf_path, 4096)
if b"<sdf version=\"1.9\">" not in sdf_prefix:
    raise RuntimeError("SDF output is missing its SDF 1.9 model document")

second = json.loads(run(["generate", recipe_path, "--out", output_root, *formats]).stdout)
if len(second) != 1 or second[0].get("cache_hit") is not True:
    raise RuntimeError(f"identical second generation did not hit cache: {second}")
if second[0].get("directory") != record.get("directory"):
    raise RuntimeError("cache hit returned a different output directory")
print(
    f"Generated Blender artifacts ({sorted(artifact_formats)}); repeated request hit cache.",
    flush=True,
)

malformed = smoke_root / "malformed.json"
malformed.write_text("{\n")
expect_failure(["validate", malformed], "EOF while parsing")

unknown_recipe = dict(recipe)
unknown_recipe["generator"] = "unregistered-backend"
unknown_path = smoke_root / "unknown-generator.json"
unknown_path.write_text(json.dumps(unknown_recipe))
expect_failure(
    ["generate", unknown_path, "--out", smoke_root / "unknown-output", "--format", "glb"],
    "is not registered",
)
expect_failure(
    ["generate", recipe_path, "--out", smoke_root / "invalid-format", "--format", "not-a-format"],
    "invalid value",
)
# A 2048-pixel bake takes far longer than one second, so the worker deadline must end the call.
expect_failure(
    [
        "catalog", "generate", "catalogs/foundry/catalog.json", "asteroid",
        "--set", "base_color_resolution=2048", "--set", "normal_resolution=2048",
        "--out", smoke_root / "worker-timeout", "--format", "glb", "--no-cache",
        "--worker-timeout", "1",
    ],
    "request timeout and was terminated",
)



def process_state(pid):
    """Return the /proc state letter of `pid`, or None once it no longer exists."""
    try:
        return Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()[0]
    except FileNotFoundError:
        return None


def busy_worker_of(parent):
    """Return the pid of `parent`'s worker once it is executing a generate request."""
    for entry in Path("/proc").iterdir():
        if not entry.name.isdigit():
            continue
        try:
            fields = (entry / "stat").read_text().rsplit(")", 1)[1].split()
            argv = (entry / "cmdline").read_bytes().split(b"\0")
        except OSError:
            continue
        if int(fields[1]) != parent or b"__worker" not in argv:
            continue
        if has_pending_generate(Path(os.fsdecode(argv[argv.index(b"--session") + 1]))):
            return int(entry.name)
    return None


def has_pending_generate(session):
    """Whether `session` holds a generate request without a response yet."""
    for request in session.glob("request-*.json"):
        response = session / request.name.replace("request-", "response-")
        try:
            generating = '"action":"generate"' in request.read_text()
        except OSError:
            continue
        if generating and not response.exists():
            return True
    return False


# A worker whose parent dies mid-request must exit promptly instead of finishing the request.
orphaning_parent = subprocess.Popen(
    [
        str(cli), "catalog", "generate", "catalogs/foundry/catalog.json", "asteroid",
        "--set", "base_color_resolution=2048", "--set", "normal_resolution=2048",
        "--out", str(smoke_root / "orphaned-worker"), "--format", "glb", "--no-cache",
    ],
    cwd=repo_root,
    stdout=subprocess.DEVNULL,
    stderr=subprocess.DEVNULL,
)
busy_deadline = time.monotonic() + timeout
orphan = None
while orphan is None:
    if orphaning_parent.poll() is not None:
        raise RuntimeError(f"CLI exited ({orphaning_parent.returncode}) before its worker was busy")
    if time.monotonic() > busy_deadline:
        orphaning_parent.kill()
        orphaning_parent.wait()
        raise RuntimeError("worker never started the generate request")
    time.sleep(0.1)
    orphan = busy_worker_of(orphaning_parent.pid)
orphaning_parent.kill()
orphaning_parent.wait()
orphaned_at = time.monotonic()
while process_state(orphan) not in (None, "Z"):
    if time.monotonic() - orphaned_at > 15:
        os.kill(orphan, 9)
        raise RuntimeError(f"busy worker {orphan} kept running 15 s after its parent died")
    time.sleep(0.1)
print(f"Orphaned busy worker exited {time.monotonic() - orphaned_at:.1f} s after its parent died", flush=True)

print(f"Isolated Blender CLI smoke results: {smoke_root}", flush=True)
