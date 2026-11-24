#!/usr/bin/env python3
"""Build and inspect a SimForge sdist and wheel from the project Git source."""

from __future__ import annotations

import argparse
import os
import shutil
import subprocess
import sys
import sysconfig
import tempfile
from pathlib import Path

if __package__:
    from .check_python_package import PackageCheckError, check_package
else:
    from check_python_package import PackageCheckError, check_package


def aliases(path: Path) -> set[Path]:
    absolute = path.expanduser().absolute()
    return {item for item in (absolute, absolute.resolve()) if item != Path(item.anchor)}


def build_environment(project: Path, scratch: Path) -> tuple[dict[str, str], list[str]]:
    env = os.environ.copy()
    env.update(TMPDIR=str(scratch), TMP=str(scratch), TEMP=str(scratch))
    home = Path(env.get("HOME", str(Path.home())))
    roots = [
        (project, "."), (scratch, "../tmp"),
        (Path(env.get("RUSTUP_HOME", str(home / ".rustup"))), "../rustup"),
        (Path(env.get("CARGO_HOME", str(home / ".cargo"))), "../cargo"),
        (home, "../home"),
    ]
    rustc = env.get("RUSTC", "rustc")
    result = subprocess.run(
        [rustc, "--print", "sysroot"], cwd=project, check=True,
        capture_output=True, text=True, env=env,
    )
    if not result.stdout.strip():
        raise RuntimeError("rustc returned an empty sysroot")
    roots.append((Path(result.stdout.strip()), "../sysroot"))
    target = Path(env["CARGO_TARGET_DIR"]) if env.get("CARGO_TARGET_DIR") else None
    if target:
        if not target.is_absolute():
            target = project / target
        env["CARGO_TARGET_DIR"] = str(target)
        roots.append((target, "../target"))
    remaps = sorted(
        ((str(alias), replacement) for path, replacement in roots for alias in aliases(path)),
        key=lambda item: len(item[0]),
    )
    if "CARGO_ENCODED_RUSTFLAGS" in env:
        encoded = env["CARGO_ENCODED_RUSTFLAGS"]
        flags = encoded.split("\x1f") if encoded else []
    else:
        flags = env.get("RUSTFLAGS", "").split()
    flags.extend(f"--remap-path-prefix={source}={dest}" for source, dest in remaps)
    env["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(flags)
    env["MATURIN_PEP517_ARGS"] = "--locked --compatibility pypi"
    forbidden = sorted({
        str(alias) for path, _ in roots if path != scratch for alias in aliases(path)
    })
    return env, forbidden


def build(project: Path, outdir: Path, no_isolation: bool) -> None:
    outdir.mkdir(parents=True, exist_ok=True)
    temp_root = Path("/tmp") if os.name == "posix" and Path("/tmp").is_dir() else None
    with tempfile.TemporaryDirectory(prefix="simforge-python-build-", dir=temp_root) as tmp:
        scratch = Path(tmp).resolve()
        dist = scratch / "dist"
        dist.mkdir()
        env, forbidden = build_environment(project, scratch)
        command = [sys.executable, "-m", "build"]
        if no_isolation:
            env["PATH"] = os.pathsep.join((sysconfig.get_path("scripts"), *os.get_exec_path(env)))
            command.append("--no-isolation")
        subprocess.run([*command, "--outdir", str(dist), str(project)], check=True, env=env)
        wheels, sdists = list(dist.glob("*.whl")), list(dist.glob("*.tar.gz"))
        if len(wheels) != 1 or len(sdists) != 1:
            raise RuntimeError(f"expected one wheel and sdist, found {len(wheels)} and {len(sdists)}")
        archives = (sdists[0], wheels[0])
        check_package(str(wheels[0]), str(sdists[0]), forbidden_paths=forbidden)
        with tempfile.TemporaryDirectory(prefix=".simforge-publish-", dir=outdir) as publish:
            staged = Path(publish)
            for archive in archives:
                shutil.copy2(archive, staged / archive.name)
            for archive in archives:
                os.replace(staged / archive.name, outdir / archive.name)
        print(f"Built and inspected: {outdir / archives[0].name} {outdir / archives[1].name}")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--no-isolation", action="store_true", help="use installed build tools")
    parser.add_argument("--outdir", type=Path, default=Path("dist"))
    args = parser.parse_args()
    try:
        project = Path(__file__).resolve().parents[1]
        build(project, args.outdir.resolve(), args.no_isolation)
    except (OSError, subprocess.CalledProcessError, PackageCheckError, RuntimeError) as error:
        print(f"Python package build failed: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
