#!/usr/bin/env python3
"""Inspect a SimForge wheel and sdist without installing either archive."""

from __future__ import annotations

import argparse
import hashlib
import os
import re
import sys
import tarfile
import zipfile
from collections.abc import Iterator, Sequence
from dataclasses import dataclass
from email import policy
from email.parser import BytesHeaderParser
from pathlib import Path, PurePosixPath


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


def path_pattern(paths: Sequence[str]) -> tuple[re.Pattern[bytes], int] | None:
    """Compile raw and file-URI spellings for absolute build paths."""
    alternatives: set[bytes] = set()
    for value in paths:
        path = Path(value)
        if not path.is_absolute() or path == Path(path.anchor):
            fail("forbidden build paths must be absolute non-root paths")
        path = Path(os.path.abspath(value))
        spellings = {
            os.fsencode(path),
            os.fsencode(path.as_posix()),
            path.as_uri().encode("ascii"),
        }
        alternatives.update(spellings)
    if not alternatives:
        return None
    escaped = b"|".join(re.escape(value) for value in sorted(alternatives))
    boundary = b"[/\\\\?#\"'\0,)}\r\n\t:]"
    return re.compile(b"(?:" + escaped + b")" + boundary), max(map(len, alternatives))


class PathCheckingStream:
    """Scan a wheel member while preserving bounded, single-pass reads."""

    def __init__(
        self,
        stream,
        scanner: tuple[re.Pattern[bytes], int],
        member: str,
    ):
        self._stream = stream
        self._pattern, self._overlap = scanner
        self._member = member
        self._tail = b""

    def read(self, size: int) -> bytes:
        if size == 0:
            return self._stream.read(0)
        read_size = _STREAM_CHUNK_BYTES if size < 0 else min(size, _STREAM_CHUNK_BYTES)
        chunk = self._stream.read(read_size)
        if chunk:
            data = self._tail + chunk
            if self._pattern.search(data):
                fail(f"wheel contains an absolute build path in {self._member}")
            self._tail = data[-self._overlap :]
        else:
            if self._pattern.search(self._tail + b"\0"):
                fail(f"wheel contains an absolute build path in {self._member}")
        return chunk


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


def fingerprint_bounded(
    stream, limit: int, label: str, member: str, *, require_text: bool = True
) -> tuple[int, bytes]:
    digest = hashlib.sha256()
    size = 0
    has_content = not require_text
    for chunk in bounded_chunks(stream, limit, label, member):
        size += len(chunk)
        digest.update(chunk)
        has_content = has_content or bool(chunk.strip())
    if not has_content:
        fail(f"{label} has an empty Python dependency notice: {member}")
    return size, digest.digest()


_CACHE_DIRS = {"__pycache__", ".pytest_cache", ".mypy_cache", ".ruff_cache"}
_LICENSE_FILES = {"LICENSE-APACHE", "LICENSE-MIT"}
_NOTICE = "THIRD-PARTY-NOTICES.txt"
_SDIST_PYTHON = "crates/simforge_py/python/"
_PAIR_FILES = ("__init__.py", "__init__.pyi", "blender.py", "py.typed", _NOTICE)
_WHEEL_FILES = {"simforge/" + name for name in _PAIR_FILES}
_SDIST_FILES = {_SDIST_PYTHON + path for path in _WHEEL_FILES}
_HASHED_FILES = {"wheel": _WHEEL_FILES, "sdist": _SDIST_FILES}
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
# Keep text needed for metadata and license checks. Compare shared Python files by digest.
_CONTENT_MEMBERS = {
    "wheel": re.compile(
        rf"simforge-[^/]+\.dist-info/(?:METADATA|licenses/(?:{_LICENSE_NAMES}))"
    ),
    "sdist": re.compile(rf"[^/]+/(?:{_LICENSE_NAMES}|PKG-INFO|README\.md)"),
}


def retains_contents(label: str, member: str) -> bool:
    return _CONTENT_MEMBERS[label].fullmatch(member) is not None


def read_member(
    stream, limit: int, label: str, member: str
) -> tuple[int, bytes | None]:
    relative = member if label == "wheel" else member.partition("/")[2]
    if relative in _HASHED_FILES[label]:
        return fingerprint_bounded(stream, limit, label, member, require_text=relative.endswith(_NOTICE))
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


def wheel_members(
    path: str,
    forbidden_paths: Sequence[str] = (),
) -> tuple[set[str], dict[str, bytes]]:
    try:
        with zipfile.ZipFile(path) as archive:
            scanner = path_pattern(forbidden_paths)
            paths: set[str] = set()
            files: dict[str, bytes] = {}
            items = archive.infolist()
            check_member_count(len(items), "wheel")
            total_size = 0
            for item in items:
                member_name = item.filename.encode("utf-8") + b"\0"
                if scanner is not None and scanner[0].search(member_name):
                    fail(
                        "wheel contains an absolute build path in an archive member name"
                    )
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
                    if scanner is not None:
                        stream = PathCheckingStream(stream, scanner, item.filename)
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


@dataclass(frozen=True)
class PackageContents:
    version: str
    readme_digest: bytes
    file_digests: dict[str, bytes]


def package_contents(
    files: dict[str, bytes], prefix: str, headers: bytes, readme: bytes
) -> PackageContents:
    versions = BytesHeaderParser(policy=policy.default).parsebytes(headers).get_all("Version", [])
    if len(versions) != 1 or not versions[0].strip():
        fail("package metadata must contain one Version field")
    # Core metadata may add a terminal newline to the Markdown description.
    markdown = readme.replace(b"\r\n", b"\n").rstrip(b"\n")
    return PackageContents(
        versions[0].strip(),
        hashlib.sha256(markdown).digest(),
        {name: files[prefix + name] for name in _PAIR_FILES},
    )


def inspect_wheel(path: str, forbidden_paths: Sequence[str]) -> PackageContents:
    paths, files = wheel_members(path, forbidden_paths)
    check_no_caches(paths, "wheel")
    missing = sorted(_WHEEL_FILES - paths)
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

    metadata_paths = sorted(name for name in paths if _WHEEL_METADATA.fullmatch(name))
    if len(metadata_paths) != 1:
        fail(f"expected one simforge dist-info/METADATA, found {len(metadata_paths)}")
    metadata = files[metadata_paths[0]].replace(b"\r\n", b"\n")
    headers, _, description = metadata.partition(b"\n\n")
    dist_info = metadata_paths[0].removesuffix("/METADATA")
    check_licenses(paths, files, f"{dist_info}/licenses/", "wheel")
    check_wheel_metadata(headers.decode("utf-8", errors="replace"))
    contents = package_contents(files, "simforge/", headers, description)
    print("Wheel passed. Checked the extension, Python files, types, metadata and licenses.")
    return contents


def check_wheel(path: str, forbidden_paths: Sequence[str] = ()) -> bytes:
    return inspect_wheel(path, forbidden_paths).file_digests[_NOTICE]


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
        {PurePosixPath(name).parts[0] for name in paths if PurePosixPath(name).parts}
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


def inspect_sdist(path: str) -> PackageContents:
    paths, files = normalized_sdist(*sdist_members(path))
    check_sdist_layout(paths)
    check_no_caches(paths, "sdist")
    check_licenses(paths, files, "", "sdist")
    required = {
        "README.md",
        "PKG-INFO",
        "pyproject.toml",
        "Cargo.toml",
        "crates/simforge_py/Cargo.toml",
        "crates/simforge_py/Cargo.lock",
        "crates/simforge_py/src/lib.rs",
        *_SDIST_FILES,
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
    headers = files["PKG-INFO"].replace(b"\r\n", b"\n").partition(b"\n\n")[0]
    contents = package_contents(files, _SDIST_PYTHON + "simforge/", headers, files["README.md"])
    print(f"Sdist passed. Checked the package files and listed sources for {len(_SDIST_NATIVE_CRATES)} Rust crates.")
    return contents


def check_sdist(path: str) -> bytes:
    return inspect_sdist(path).file_digests[_NOTICE]


def check_package(wheel: str, sdist: str, forbidden_paths: Sequence[str] = ()) -> None:
    built = inspect_wheel(wheel, forbidden_paths)
    source = inspect_sdist(sdist)
    if built.version != source.version:
        fail("wheel and sdist versions differ")
    if built.readme_digest != source.readme_digest:
        fail("wheel displayed README differs from sdist README")
    for name in _PAIR_FILES:
        if built.file_digests[name] != source.file_digests[name]:
            if name == _NOTICE:
                fail("wheel and sdist Python dependency notices differ")
            fail(f"wheel and sdist Python package file differs: {name}")
    print("Wheel and sdist match on version, README, Python files and dependency notices.")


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
