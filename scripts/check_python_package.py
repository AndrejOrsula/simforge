#!/usr/bin/env python3
"""Inspect a SimForge wheel and sdist without installing either archive."""

from __future__ import annotations

import argparse
import hashlib
import re
import sys
import tarfile
import zipfile
from collections.abc import Iterator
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


_STREAM_CHUNK_BYTES = 1024 * 1024


def bounded_chunks(stream, limit: int, label: str, member: str) -> Iterator[bytes]:
    """Yield fixed-size chunks, reading at most one byte past the byte budget."""
    size = 0
    while size <= limit:
        chunk = stream.read(min(_STREAM_CHUNK_BYTES, limit + 1 - size))
        if not chunk:
            return
        size += len(chunk)
        if size > limit:
            break
        yield chunk
    fail(f"{label} actual uncompressed data exceeds limit at {member}")


def skip_bounded(stream, limit: int, label: str, member: str) -> int:
    return sum(len(chunk) for chunk in bounded_chunks(stream, limit, label, member))


def fingerprint_bounded(stream, limit: int, label: str, member: str) -> tuple[int, bytes]:
    digest = hashlib.sha256()
    size = 0
    has_content = False
    for chunk in bounded_chunks(stream, limit, label, member):
        size += len(chunk)
        digest.update(chunk)
        has_content = has_content or bool(chunk.strip())
    if not has_content:
        fail(f"{label} has an empty Python dependency notice: {member}")
    return size, digest.digest()


_CACHE_DIRS = {"__pycache__", ".pytest_cache", ".mypy_cache", ".ruff_cache"}
_LICENSE_FILES = {"LICENSE-APACHE", "LICENSE-MIT"}
_WHEEL_PYTHON_NOTICES = "simforge/THIRD-PARTY-NOTICES.txt"
_SDIST_PYTHON_NOTICES = "crates/simforge_py/python/simforge/THIRD-PARTY-NOTICES.txt"
_SDIST_PYTHON_NOTICE_PARTS = PurePosixPath(_SDIST_PYTHON_NOTICES).parts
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
    "README.md",
}
_LICENSE_NAMES = "|".join(re.escape(name) for name in sorted(_LICENSE_FILES))
_WHEEL_METADATA = re.compile(r"simforge-[^/]+\.dist-info/METADATA")
# The only member contents retained: check_wheel needs metadata and license
# text, check_sdist needs license text; Python notice files retain only their
# streamed SHA-256 digest. Other members are size-checked and discarded.
_CONTENT_MEMBERS = {
    "wheel": re.compile(
        rf"simforge-[^/]+\.dist-info/(?:METADATA|licenses/(?:{_LICENSE_NAMES}))"
    ),
    "sdist": re.compile(rf"[^/]+/(?:{_LICENSE_NAMES})"),
}


def retains_contents(label: str, member: str) -> bool:
    return _CONTENT_MEMBERS[label].fullmatch(member) is not None


def is_python_notice(label: str, member: str) -> bool:
    if label == "wheel":
        return member == _WHEEL_PYTHON_NOTICES
    return PurePosixPath(member).parts[1:] == _SDIST_PYTHON_NOTICE_PARTS


def read_member(stream, limit: int, label: str, member: str) -> tuple[int, bytes | None]:
    if is_python_notice(label, member):
        return fingerprint_bounded(stream, limit, label, member)
    if retains_contents(label, member):
        contents = read_bounded(stream, limit, label, member)
        return len(contents), contents
    return skip_bounded(stream, limit, label, member), None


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
            paths: set[str] = set()
            files: dict[str, bytes] = {}
            items = archive.infolist()
            check_member_count(len(items), "wheel")
            total_size = 0
            for item in items:
                if item.is_dir():
                    continue
                if item.filename in paths:
                    fail(f"wheel contains duplicate archive path: {item.filename}")
                check_declared_size(item.file_size, total_size, "wheel", item.filename)
                remaining = min(
                    MAX_MEMBER_UNCOMPRESSED_BYTES,
                    MAX_TOTAL_UNCOMPRESSED_BYTES - total_size,
                )
                with archive.open(item) as stream:
                    size, contents = read_member(
                        stream, remaining, "wheel", item.filename
                    )
                total_size += size
                paths.add(item.filename)
                if contents is not None:
                    files[item.filename] = contents
    except (OSError, zipfile.BadZipFile) as error:
        fail(f"cannot read wheel {path}: {error}")
    return paths, files


def unsafe_sdist_path(name: str) -> bool:
    member_path = PurePosixPath(name)
    return (
        not name
        or name.startswith("/")
        or "\\" in name
        or not member_path.parts
        or ":" in member_path.parts[0]
        or ".." in member_path.parts
    )


def check_sdist_member(item: tarfile.TarInfo, paths: set[str]) -> None:
    if unsafe_sdist_path(item.name):
        fail(f"sdist contains unsafe archive path: {item.name}")
    if not (item.isfile() or item.isdir()):
        fail(f"sdist contains unsupported archive member: {item.name}")
    if item.isfile() and item.name in paths:
        fail(f"sdist contains duplicate archive path: {item.name}")


def sdist_members(path: str) -> tuple[set[str], dict[str, bytes]]:
    try:
        with tarfile.open(path, "r:gz") as archive:
            paths: set[str] = set()
            files: dict[str, bytes] = {}
            total_size = 0
            # Iterate lazily so the member cap applies before every header is
            # materialized.
            for count, item in enumerate(archive, start=1):
                check_member_count(count, "sdist")
                check_sdist_member(item, paths)
                if item.isfile():
                    check_declared_size(item.size, total_size, "sdist", item.name)
                    stream = archive.extractfile(item)
                    if stream is None:
                        fail(f"cannot read sdist member {item.name}")
                    remaining = min(
                        MAX_MEMBER_UNCOMPRESSED_BYTES,
                        MAX_TOTAL_UNCOMPRESSED_BYTES - total_size,
                    )
                    size, contents = read_member(
                        stream, remaining, "sdist", item.name
                    )
                    total_size += size
                    paths.add(item.name)
                    if contents is not None:
                        files[item.name] = contents
    except (OSError, tarfile.TarError) as error:
        fail(f"cannot read sdist {path}: {error}")
    return paths, files


def check_wheel(path: str) -> bytes:
    paths, files = wheel_members(path)
    check_no_caches(paths, "wheel")
    required = {
        "simforge/__init__.py",
        "simforge/__init__.pyi",
        "simforge/blender.py",
        "simforge/py.typed",
        _WHEEL_PYTHON_NOTICES,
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
        if _WHEEL_METADATA.fullmatch(name)
    )
    if len(metadata_paths) != 1:
        fail(f"expected one simforge dist-info/METADATA, found {len(metadata_paths)}")
    metadata = files[metadata_paths[0]].decode("utf-8", errors="replace")
    dist_info = metadata_paths[0].removesuffix("/METADATA")
    check_licenses(paths, files, f"{dist_info}/licenses/", "wheel")
    check_wheel_metadata(metadata)
    notice_digest = files[_WHEEL_PYTHON_NOTICES]
    print(
        "wheel: passed; native extension, metadata and Python dependency notice present; "
        "Python sources/types and MIT/Apache licenses present; no caches; "
        "only the optional pytest test extra is declared"
    )
    return notice_digest


def check_wheel_metadata(metadata: str) -> None:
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


def normalized_sdist(
    paths: set[str], files: dict[str, bytes]
) -> tuple[set[str], dict[str, bytes]]:
    roots = {
        PurePosixPath(name).parts[0] for name in paths if PurePosixPath(name).parts
    }
    if len(roots) != 1:
        fail(f"sdist must contain one top-level directory, found: {sorted(roots)}")
    root = next(iter(roots))
    prefix = root + "/"
    return (
        {name[len(prefix) :] for name in paths if name.startswith(prefix)},
        {
            name[len(prefix) :]: data
            for name, data in files.items()
            if name.startswith(prefix)
        },
    )


def check_sdist_layout(paths: set[str]) -> None:
    unexpected_roots = sorted(
        {
            PurePosixPath(name).parts[0]
            for name in paths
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
        for name in paths
        if len(PurePosixPath(name).parts) > 1
        and PurePosixPath(name).parts[0] == "crates"
    }
    unexpected_crates = sorted(crate_roots - _SDIST_NATIVE_CRATE_ROOTS)
    if unexpected_crates:
        fail(
            "sdist contains unexpected crate directories: "
            + ", ".join(unexpected_crates)
        )


def check_sdist(path: str) -> bytes:
    paths, files = normalized_sdist(*sdist_members(path))
    check_sdist_layout(paths)
    check_no_caches(paths, "sdist")
    check_licenses(paths, files, "", "sdist")
    required = {
        "README.md",
        "pyproject.toml",
        "Cargo.toml",
        "crates/simforge_py/Cargo.toml",
        "crates/simforge_py/Cargo.lock",
        "crates/simforge_py/src/lib.rs",
        "crates/simforge_py/python/simforge/__init__.py",
        "crates/simforge_py/python/simforge/__init__.pyi",
        "crates/simforge_py/python/simforge/blender.py",
        "crates/simforge_py/python/simforge/py.typed",
        _SDIST_PYTHON_NOTICES,
    }
    missing = sorted(required - paths)
    if missing:
        fail(f"sdist is missing required build/type files: {', '.join(missing)}")

    missing_crate_files = sorted(
        f"crates/{crate}/{file}"
        for crate in _SDIST_NATIVE_CRATES
        for file in ("Cargo.toml", "src/lib.rs")
        if f"crates/{crate}/{file}" not in paths
    )
    if missing_crate_files:
        fail(
            f"sdist is missing expected native crate files: {', '.join(missing_crate_files)}"
        )
    missing_module_files = sorted(_SDIST_NATIVE_MODULE_FILES - paths)
    if missing_module_files:
        fail(
            "sdist is missing expected native module files: "
            + ", ".join(missing_module_files)
        )
    notice_digest = files[_SDIST_PYTHON_NOTICES]
    print(
        "sdist: passed; root workspace, standalone lock, Python types, dependency notice, licenses, "
        f"and expected native crates present (crates/{', crates/'.join(_SDIST_NATIVE_CRATES)}); no caches"
    )
    print(
        "sdist scope: checks the declared native crate manifests and src/lib.rs files, plus core catalog.rs/cancellation.rs/error.rs/generation.rs/recipe.rs/scene.rs/seed.rs, engine engine.rs/verify.rs and native graph_eval.rs/native_generator.rs/quality.rs; does not resolve Cargo dependencies or inspect other Rust module/include! references; agent modules are excluded"
    )
    return notice_digest


def check_package(wheel: str, sdist: str) -> None:
    wheel_notice_digest = check_wheel(wheel)
    sdist_notice_digest = check_sdist(sdist)
    if wheel_notice_digest != sdist_notice_digest:
        fail("wheel and sdist Python dependency notices differ")
    print("Python dependency notices: wheel and sdist contents match (SHA-256)")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("wheel", help="built .whl archive")
    parser.add_argument("sdist", help="built .tar.gz source distribution")
    args = parser.parse_args()
    try:
        check_package(args.wheel, args.sdist)
    except PackageCheckError as error:
        print(f"python package check: failed: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
