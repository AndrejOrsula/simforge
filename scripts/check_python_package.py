#!/usr/bin/env python3
"""Inspect a SimForge wheel and sdist without installing either archive."""

from __future__ import annotations

import argparse
import re
import sys
import tarfile
import zipfile
from pathlib import PurePosixPath


class PackageCheckError(Exception):
    pass


# These limits are deliberately well above current SimForge package sizes while
# keeping archive inspection bounded when an input archive is untrusted.
MAX_ARCHIVE_MEMBERS = 100_000
MAX_MEMBER_UNCOMPRESSED_BYTES = 1 * 1024 * 1024 * 1024
MAX_TOTAL_UNCOMPRESSED_BYTES = 4 * 1024 * 1024 * 1024


def fail(message: str) -> None:
    raise PackageCheckError(message)


def check_member_count(count: int, label: str) -> None:
    if count > MAX_ARCHIVE_MEMBERS:
        fail(
            f"{label} exceeds archive member limit "
            f"({count} > {MAX_ARCHIVE_MEMBERS})"
        )


def check_declared_size(size: int, total: int, label: str, member: str) -> None:
    if size < 0:
        fail(f"{label} has invalid declared size for {member}: {size}")
    if size > MAX_MEMBER_UNCOMPRESSED_BYTES:
        fail(
            f"{label} member exceeds uncompressed size limit: {member} "
            f"({size} > {MAX_MEMBER_UNCOMPRESSED_BYTES})"
        )
    if size > MAX_TOTAL_UNCOMPRESSED_BYTES - total:
        fail(
            f"{label} exceeds aggregate uncompressed size limit at {member} "
            f"({total + size} > {MAX_TOTAL_UNCOMPRESSED_BYTES})"
        )


def read_bounded(stream, limit: int, label: str, member: str) -> bytes:
    # Read one byte past the remaining budget so a false size header cannot
    # make the checker accept more data than the declared cap.
    data = bytearray()
    while len(data) <= limit:
        chunk = stream.read(limit + 1 - len(data))
        if not chunk:
            break
        data.extend(chunk)
    if len(data) > limit:
        fail(f"{label} actual uncompressed data exceeds limit at {member}")
    return bytes(data)


_CACHE_DIRS = {"__pycache__", ".pytest_cache", ".mypy_cache", ".ruff_cache"}
_LICENSE_FILES = {"LICENSE-APACHE", "LICENSE-MIT"}
_SDIST_NATIVE_CRATES = (
    "simforge_py",
    "simforge_core",
    "simforge_graph",
    "simforge_format",
    "simforge_native",
    "simforge_engine",
)
_SDIST_NATIVE_MODULE_FILES = {
    "crates/simforge_core/src/catalog.rs",
    "crates/simforge_core/src/cancellation.rs",
    "crates/simforge_core/src/error.rs",
    "crates/simforge_core/src/generation.rs",
    "crates/simforge_core/src/recipe.rs",
    "crates/simforge_core/src/scene.rs",
    "crates/simforge_core/src/seed.rs",
    "crates/simforge_engine/src/engine.rs",
    "crates/simforge_engine/src/verify.rs",
    "crates/simforge_native/src/graph_eval.rs",
    "crates/simforge_native/src/native_generator.rs",
    "crates/simforge_native/src/quality.rs",
}
_SDIST_NATIVE_CRATE_ROOTS = {f"crates/{crate}" for crate in _SDIST_NATIVE_CRATES}
_SDIST_ROOT_FILES = {
    "Cargo.toml",
    "pyproject.toml",
    "LICENSE-APACHE",
    "LICENSE-MIT",
    "PKG-INFO",
}


def check_no_caches(paths: set[str], label: str) -> None:
    bad = sorted(
        path
        for path in paths
        if _CACHE_DIRS.intersection(PurePosixPath(path).parts)
        or path.endswith((".pyc", ".pyo"))
    )
    if bad:
        fail(f"{label} contains cache/bytecode files: {', '.join(bad)}")


def check_licenses(
    paths: set[str], files: dict[str, bytes], prefix: str, label: str
) -> None:
    missing = sorted(
        f"{prefix}{name}" for name in _LICENSE_FILES if f"{prefix}{name}" not in paths
    )
    if missing:
        fail(f"{label} is missing license files: {', '.join(missing)}")
    empty = sorted(
        f"{prefix}{name}"
        for name in _LICENSE_FILES
        if not files[f"{prefix}{name}"].strip()
    )
    if empty:
        fail(f"{label} has empty license files: {', '.join(empty)}")


def wheel_members(path: str) -> tuple[set[str], dict[str, bytes]]:
    try:
        with zipfile.ZipFile(path) as archive:
            files: dict[str, bytes] = {}
            items = archive.infolist()
            check_member_count(len(items), "wheel")
            total_size = 0
            for item in items:
                if item.is_dir():
                    continue
                if item.filename in files:
                    fail(f"wheel contains duplicate archive path: {item.filename}")
                check_declared_size(item.file_size, total_size, "wheel", item.filename)
                remaining = min(
                    MAX_MEMBER_UNCOMPRESSED_BYTES,
                    MAX_TOTAL_UNCOMPRESSED_BYTES - total_size,
                )
                with archive.open(item) as stream:
                    contents = read_bounded(stream, remaining, "wheel", item.filename)
                total_size += len(contents)
                files[item.filename] = contents
    except (OSError, zipfile.BadZipFile) as error:
        fail(f"cannot read wheel {path}: {error}")
    return set(files), files


def sdist_members(path: str) -> tuple[set[str], dict[str, bytes]]:
    try:
        with tarfile.open(path, "r:gz") as archive:
            files: dict[str, bytes] = {}
            total_size = 0
            # Iterate lazily so the member cap applies before every header is
            # materialized.
            for count, item in enumerate(archive, start=1):
                check_member_count(count, "sdist")
                member_path = PurePosixPath(item.name)
                if (
                    not item.name
                    or item.name.startswith("/")
                    or "\\" in item.name
                    or not member_path.parts
                    or ":" in member_path.parts[0]
                    or ".." in member_path.parts
                ):
                    fail(f"sdist contains unsafe archive path: {item.name}")
                if not (item.isfile() or item.isdir()):
                    fail(f"sdist contains unsupported archive member: {item.name}")
                if item.isfile():
                    if item.name in files:
                        fail(f"sdist contains duplicate archive path: {item.name}")
                    check_declared_size(item.size, total_size, "sdist", item.name)
                    stream = archive.extractfile(item)
                    if stream is None:
                        fail(f"cannot read sdist member {item.name}")
                    remaining = min(
                        MAX_MEMBER_UNCOMPRESSED_BYTES,
                        MAX_TOTAL_UNCOMPRESSED_BYTES - total_size,
                    )
                    contents = read_bounded(stream, remaining, "sdist", item.name)
                    total_size += len(contents)
                    files[item.name] = contents
    except (OSError, tarfile.TarError) as error:
        fail(f"cannot read sdist {path}: {error}")
    return set(files), files


def check_wheel(path: str) -> None:
    paths, files = wheel_members(path)
    check_no_caches(paths, "wheel")
    required = {
        "simforge/__init__.py",
        "simforge/__init__.pyi",
        "simforge/py.typed",
    }
    missing = sorted(required - paths)
    if missing:
        fail(f"wheel is missing required package/type files: {', '.join(missing)}")

    extensions = sorted(
        name
        for name in paths
        if name.startswith("simforge/_simforge")
        and name.endswith((".so", ".pyd", ".dylib"))
    )
    if not extensions:
        fail("wheel has no native simforge._simforge extension library")

    metadata_paths = sorted(
        name
        for name in paths
        if re.fullmatch(r"simforge-[^/]+\.dist-info/METADATA", name)
    )
    if len(metadata_paths) != 1:
        fail(f"expected one simforge dist-info/METADATA, found {len(metadata_paths)}")
    metadata = files[metadata_paths[0]].decode("utf-8", errors="replace")
    dist_info = metadata_paths[0].removesuffix("/METADATA")
    check_licenses(paths, files, f"{dist_info}/licenses/", "wheel")
    if not re.search(r"(?im)^Name: simforge\s*$", metadata):
        fail("wheel metadata does not declare Name: simforge")
    if not re.search(r"(?im)^Requires-Python: >=3\.10\s*$", metadata):
        fail("wheel metadata does not declare Requires-Python: >=3.10")
    if re.search(r"(?im)^Classifier: Framework :: Robot Framework\s*$", metadata):
        fail("wheel metadata contains the unrelated Robot Framework classifier")
    runtime_deps = [
        line
        for line in metadata.splitlines()
        if line.lower().startswith("requires-dist:")
        and not re.fullmatch(
            r"(?i)Requires-Dist:\s*pytest\s*;\s*extra\s*==\s*['\"]test['\"]",
            line,
        )
    ]
    if runtime_deps:
        fail(f"native wheel declares unexpected runtime dependencies: {runtime_deps}")
    print(
        "wheel: passed; native extension and metadata present; "
        "Python sources/types and MIT/Apache licenses present; no caches; "
        "only the optional pytest test extra is declared"
    )


def normalized_sdist(files: dict[str, bytes]) -> dict[str, bytes]:
    roots = {
        PurePosixPath(name).parts[0] for name in files if PurePosixPath(name).parts
    }
    if len(roots) != 1:
        fail(f"sdist must contain one top-level directory, found: {sorted(roots)}")
    root = next(iter(roots))
    prefix = root + "/"
    return {
        name[len(prefix) :]: data
        for name, data in files.items()
        if name.startswith(prefix)
    }


def check_sdist(path: str) -> None:
    _, raw_files = sdist_members(path)
    files = normalized_sdist(raw_files)
    unexpected_roots = sorted(
        {
            PurePosixPath(name).parts[0]
            for name in files
            if PurePosixPath(name).parts
        }
        - {"crates"}
        - _SDIST_ROOT_FILES
    )
    if unexpected_roots:
        fail(
            "sdist contains unexpected top-level content: "
            + ", ".join(unexpected_roots)
        )
    crate_roots = {
        "/".join(PurePosixPath(name).parts[:2])
        for name in files
        if len(PurePosixPath(name).parts) > 1
        and PurePosixPath(name).parts[0] == "crates"
    }
    unexpected_crates = sorted(crate_roots - _SDIST_NATIVE_CRATE_ROOTS)
    if unexpected_crates:
        fail(
            "sdist contains unexpected crate directories: "
            + ", ".join(unexpected_crates)
        )
    check_no_caches(set(files), "sdist")
    check_licenses(set(files), files, "", "sdist")
    required = {
        "pyproject.toml",
        "Cargo.toml",
        "crates/simforge_py/Cargo.toml",
        "crates/simforge_py/Cargo.lock",
        "crates/simforge_py/src/lib.rs",
        "crates/simforge_py/python/simforge/__init__.py",
        "crates/simforge_py/python/simforge/__init__.pyi",
        "crates/simforge_py/python/simforge/py.typed",
    }
    missing = sorted(required - files.keys())
    if missing:
        fail(f"sdist is missing required build/type files: {', '.join(missing)}")

    missing_crate_files = sorted(
        f"crates/{crate}/{file}"
        for crate in _SDIST_NATIVE_CRATES
        for file in ("Cargo.toml", "src/lib.rs")
        if f"crates/{crate}/{file}" not in files
    )
    if missing_crate_files:
        fail(
            f"sdist is missing expected native crate files: {', '.join(missing_crate_files)}"
        )
    missing_module_files = sorted(_SDIST_NATIVE_MODULE_FILES - files.keys())
    if missing_module_files:
        fail(
            "sdist is missing expected native module files: "
            + ", ".join(missing_module_files)
        )
    print(
        "sdist: passed; root workspace, standalone lock, Python types, licenses, "
        f"and expected native crates present (crates/{', crates/'.join(_SDIST_NATIVE_CRATES)}); no caches"
    )
    print(
        "sdist scope: checks the declared native crate manifests and src/lib.rs files, plus core catalog.rs/cancellation.rs/error.rs/generation.rs/recipe.rs/scene.rs/seed.rs, engine engine.rs/verify.rs and native graph_eval.rs/native_generator.rs/quality.rs; does not resolve Cargo dependencies or inspect other Rust module/include! references; agent modules are excluded"
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("wheel", help="built .whl archive")
    parser.add_argument("sdist", help="built .tar.gz source distribution")
    args = parser.parse_args()
    try:
        check_wheel(args.wheel)
        check_sdist(args.sdist)
    except PackageCheckError as error:
        print(f"python package check: failed: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
