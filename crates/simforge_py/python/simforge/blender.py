"""Small stdlib wrapper around the SimForge Blender-capable CLI."""

from __future__ import annotations

import contextlib
import json
import os
import shutil
import signal
import subprocess
import tempfile
from collections.abc import Iterator, Mapping, Sequence
from pathlib import Path
from typing import Any


BAKE_EXTENSION = "blender:bake"
# The CLI's recipe JSON cap (`simforge_core::MAX_RECIPE_JSON_BYTES`).
RECIPE_JSON_LIMIT = 1_048_576


class SimforgeCliError(RuntimeError):
    """A SimForge CLI invocation failed."""

    def __init__(self, returncode: int, stderr: str, argv: Sequence[str]) -> None:
        self.returncode = returncode
        self.stderr = stderr
        self.argv = list(argv)
        super().__init__(f"SimForge CLI exited with status {returncode}: {stderr.strip()}")


def find_executable(executable: str | os.PathLike[str] | None = None) -> str:
    """Find the CLI using explicit, environment, then PATH precedence."""
    if executable is not None:
        return os.fspath(executable)
    candidate = os.environ.get("SIMFORGE_EXECUTABLE")
    if candidate:
        return candidate
    found = shutil.which("simforge")
    if found is None:
        raise FileNotFoundError("simforge executable not found; set SIMFORGE_EXECUTABLE")
    return found


def without_bake(recipe: Mapping[str, object]) -> dict[str, object]:
    """Return a shallow copy of a recipe without its texture-bake extension.

    Generating the copy exports the unbaked Blender materials. The recipe hash, and therefore
    the cache entry, differs from the baked recipe's.
    """
    copied = dict(recipe)
    extensions = recipe.get("extensions")
    if isinstance(extensions, Mapping) and BAKE_EXTENSION in extensions:
        copied["extensions"] = {
            key: value for key, value in extensions.items() if key != BAKE_EXTENSION
        }
    return copied


def _checked_int(value: int, name: str, *, minimum: int = 0) -> int:
    if type(value) is not int or value < minimum:
        raise ValueError(f"{name} must be an integer greater than or equal to {minimum}")
    return value


def _mapping_as_dict(value: object) -> dict[object, object]:
    if isinstance(value, Mapping):
        return dict(value)
    raise TypeError(f"Object of type {type(value).__name__} is not JSON serializable")


def _write_recipe(recipe: Mapping[str, object], path: Path) -> None:
    """Write a recipe mapping as UTF-8 JSON, stopping once it exceeds the CLI's input cap.

    Any mapping serializes as a JSON object. NaN and infinities raise ``ValueError``, since the
    CLI accepts only standard JSON.
    """
    written = 0
    encoder = json.JSONEncoder(ensure_ascii=False, allow_nan=False, default=_mapping_as_dict)
    with path.open("w", encoding="utf-8") as stream:
        for chunk in encoder.iterencode(recipe):
            written += len(chunk.encode("utf-8"))
            if written > RECIPE_JSON_LIMIT:
                raise ValueError(f"recipe JSON exceeds the {RECIPE_JSON_LIMIT}-byte limit")
            stream.write(chunk)


@contextlib.contextmanager
def _recipe_path(recipe: Mapping[str, object] | str | os.PathLike[str]) -> Iterator[Path]:
    """Yield a caller path or a temporary file containing a bounded recipe mapping."""
    if isinstance(recipe, Mapping):
        with tempfile.TemporaryDirectory(prefix="simforge-") as temporary:
            path = Path(temporary) / "recipe.json"
            _write_recipe(recipe, path)
            yield path
    else:
        yield Path(recipe)


def _run(argv: Sequence[str], timeout: float | None) -> subprocess.CompletedProcess[str]:
    """Run the CLI, stopping its whole process group on timeout or interruption."""
    # The CLI runs Blender in a worker child. On POSIX a new session lets a timeout or an
    # interrupt stop that worker too; elsewhere only the CLI is killed and the worker runs
    # until its own deadline.
    posix = os.name == "posix"
    with subprocess.Popen(
        argv,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        start_new_session=posix,
    ) as process:
        try:
            stdout, stderr = process.communicate(timeout=timeout)
        except BaseException:
            if posix:
                with contextlib.suppress(ProcessLookupError):
                    os.killpg(process.pid, signal.SIGKILL)
            else:
                process.kill()
            process.communicate()
            raise
    return subprocess.CompletedProcess(argv, process.returncode, stdout, stderr)


def generate(
    recipe: Mapping[str, object] | str | os.PathLike[str],
    out: str | os.PathLike[str] = "simforge-output",
    *,
    seed: int = 0,
    count: int = 1,
    formats: Sequence[str] | None = None,
    cache: bool = True,
    max_artifact_bytes: int | None = None,
    worker_timeout: int | None = None,
    executable: str | os.PathLike[str] | None = None,
    timeout: float | None = None,
) -> list[dict[str, Any]]:
    """Generate assets through the CLI and return its JSON result.

    ``max_artifact_bytes`` replaces the CLI's 4 GiB aggregate artifact bound, which also bounds
    the Blender bake buffer estimate. ``worker_timeout`` replaces the CLI's 1200-second deadline
    for each Blender worker request (one variant); full-resolution bakes can need more.
    ``timeout`` bounds the whole call.
    """
    seed = _checked_int(seed, "seed")
    count = _checked_int(count, "count", minimum=1)
    if max_artifact_bytes is not None:
        max_artifact_bytes = _checked_int(max_artifact_bytes, "max_artifact_bytes")
    if worker_timeout is not None:
        worker_timeout = _checked_int(worker_timeout, "worker_timeout", minimum=1)
    cli = find_executable(executable)
    with _recipe_path(recipe) as recipe_path:
        argv = [
            cli,
            "generate",
            os.fspath(recipe_path),
            "--out",
            os.fspath(out),
            "--seed",
            str(seed),
            "--count",
            str(count),
        ]
        for output_format in formats or ():
            argv.extend(("--format", output_format))
        if not cache:
            argv.append("--no-cache")
        if max_artifact_bytes is not None:
            argv.extend(("--max-artifact-bytes", str(max_artifact_bytes)))
        if worker_timeout is not None:
            argv.extend(("--worker-timeout", str(worker_timeout)))
        completed = _run(argv, timeout)
        if completed.returncode != 0:
            raise SimforgeCliError(completed.returncode, completed.stderr, argv)
        return json.loads(completed.stdout)


def generate_catalog_asset(
    catalog: str | os.PathLike[str],
    asset: str,
    params: Mapping[str, object] | None = None,
    out: str | os.PathLike[str] = "simforge-output",
    *,
    seed: int = 0,
    count: int = 1,
    formats: Sequence[str] | None = None,
    cache: bool = True,
    bake: bool = True,
    max_artifact_bytes: int | None = None,
    worker_timeout: int | None = None,
    executable: str | os.PathLike[str] | None = None,
    timeout: float | None = None,
) -> list[dict[str, Any]]:
    """Instantiate one catalog asset with the native package, then generate it.

    ``bake=False`` drops the recipe's texture-bake extension (see :func:`without_bake`).
    """
    from . import catalog_recipe

    recipe = catalog_recipe(catalog, asset, params)
    if not bake:
        recipe = without_bake(recipe)
    return generate(
        recipe,
        out,
        seed=seed,
        count=count,
        formats=formats,
        cache=cache,
        max_artifact_bytes=max_artifact_bytes,
        worker_timeout=worker_timeout,
        executable=executable,
        timeout=timeout,
    )
