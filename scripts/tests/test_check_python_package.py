"""Regression checks for the native-only nested Python sdist closure."""

from __future__ import annotations

import hashlib
import sys
import tarfile
import tempfile
import unittest
import zipfile
from contextlib import redirect_stdout
from io import BytesIO, StringIO
from pathlib import Path
from unittest.mock import patch

if __name__ == "__main__" and not __package__:
    sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from scripts.check_python_package import (  # noqa: E402
    PackageCheckError,
    PathCheckingStream,
    check_package,
    check_sdist,
    check_wheel,
    fingerprint_bounded,
    path_pattern,
    sdist_members,
    skip_bounded,
    unsafe_sdist_path,
    wheel_members,
)


_NATIVE_CRATES = (
    "simforge_py",
    "simforge_core",
    "simforge_graph",
    "simforge_format",
    "simforge_native",
    "simforge_engine",
)

_NATIVE_MODULES = (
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
)


def make_wheel(
    path: Path, members: dict[str, bytes], *, compression: int = zipfile.ZIP_DEFLATED
) -> None:
    with zipfile.ZipFile(path, "w", compression=compression) as archive:
        for name, contents in members.items():
            archive.writestr(name, contents)


def make_sdist(path: Path, members: dict[str, bytes]) -> None:
    with tarfile.open(path, "w:gz") as archive:
        for name, contents in members.items():
            info = tarfile.TarInfo(f"simforge-0.2.0/{name}")
            info.size = len(contents)
            archive.addfile(info, BytesIO(contents))


def valid_members() -> dict[str, bytes]:
    members = {
        "Cargo.toml": b"[workspace]\n",
        "pyproject.toml": b"[project]\n",
        "LICENSE-APACHE": b"Apache license\n",
        "LICENSE-MIT": b"MIT license\n",
        "PKG-INFO": b"Metadata-Version: 2.4\nName: simforge\nVersion: 0.2.0\n",
        "README.md": b"# SimForge\n",
        "crates/simforge_py/Cargo.lock": b"version = 4\n",
        "crates/simforge_py/python/simforge/__init__.py": b"# package\n",
        "crates/simforge_py/python/simforge/__init__.pyi": b"# types\n",
        "crates/simforge_py/python/simforge/blender.py": b"# blender wrapper\n",
        "crates/simforge_py/python/simforge/py.typed": b"",
        "crates/simforge_py/python/simforge/THIRD-PARTY-NOTICES.txt": b"Dependency notice\n",
    }
    for crate in _NATIVE_CRATES:
        members[f"crates/{crate}/Cargo.toml"] = b"[package]\n"
        members[f"crates/{crate}/src/lib.rs"] = b"// source\n"
    members.update(dict.fromkeys(_NATIVE_MODULES, b"// source\n"))
    return members


class SdistInspectorTests(unittest.TestCase):
    def inspect(self, members: dict[str, bytes]) -> None:
        with tempfile.TemporaryDirectory() as directory:
            archive = Path(directory) / "simforge-0.2.0.tar.gz"
            make_sdist(archive, members)
            check_sdist(str(archive))

    def test_accepts_nested_six_crate_native_closure(self) -> None:
        self.inspect(valid_members())

    def test_rejects_non_native_and_unknown_nested_crates(self) -> None:
        for crate in ("simforge", "simforge_agent", "simforge_blender", "unknown"):
            with self.subTest(crate=crate):
                members = valid_members()
                members[f"crates/{crate}/src/lib.rs"] = b"// excluded\n"
                with self.assertRaisesRegex(
                    PackageCheckError, "unexpected crate directories"
                ):
                    self.inspect(members)

    def test_rejects_missing_nested_native_source(self) -> None:
        members = valid_members()
        del members["crates/simforge_core/src/lib.rs"]
        with self.assertRaisesRegex(
            PackageCheckError, "missing expected native crate files"
        ):
            self.inspect(members)

    def test_rejects_sdist_without_required_package_files(self) -> None:
        python = "crates/simforge_py/python/simforge"
        names = (
            "__init__.py",
            "__init__.pyi",
            "blender.py",
            "py.typed",
            "THIRD-PARTY-NOTICES.txt",
        )
        for member in (
            "README.md",
            "PKG-INFO",
            *(f"{python}/{name}" for name in names),
        ):
            with self.subTest(member=member):
                members = valid_members()
                del members[member]
                with self.assertRaisesRegex(
                    PackageCheckError, f"missing required build/type files: {member}"
                ):
                    self.inspect(members)

    def test_rejects_empty_sdist_dependency_notice(self) -> None:
        members = valid_members()
        members["crates/simforge_py/python/simforge/THIRD-PARTY-NOTICES.txt"] = b" \n\t"
        with self.assertRaisesRegex(
            PackageCheckError, "sdist has an empty Python dependency notice"
        ):
            self.inspect(members)

    def test_rejects_missing_extracted_native_modules(self) -> None:
        for module in _NATIVE_MODULES:
            with self.subTest(module=module):
                members = valid_members()
                del members[module]
                with self.assertRaisesRegex(
                    PackageCheckError,
                    f"missing expected native module files: {module}",
                ):
                    self.inspect(members)

    def test_rejects_old_flat_crate_layout(self) -> None:
        members = valid_members()
        members["simforge_core/src/lib.rs"] = b"// old layout\n"
        with self.assertRaisesRegex(PackageCheckError, "unexpected top-level content"):
            self.inspect(members)

    def test_rejects_empty_license_file(self) -> None:
        members = valid_members()
        members["LICENSE-MIT"] = b" \n"
        with self.assertRaisesRegex(PackageCheckError, "empty license files"):
            self.inspect(members)

    def test_rejects_unsafe_tar_member(self) -> None:
        members = valid_members()
        members["../outside"] = b"unsafe\n"
        with self.assertRaisesRegex(PackageCheckError, "unsafe archive path"):
            self.inspect(members)

    def test_rejects_bytecode_outside_cache_directories(self) -> None:
        members = valid_members()
        members["crates/simforge_core/src/stale.pyc"] = b"bytecode\n"
        with self.assertRaisesRegex(PackageCheckError, "cache/bytecode files"):
            self.inspect(members)


class UnsafeSdistPathTests(unittest.TestCase):
    def test_each_unsafe_form_is_rejected_on_its_own(self) -> None:
        for name in ("", "/etc/passwd", "pkg\\file", ".", "c:/x", "pkg/../x"):
            with self.subTest(name=name):
                self.assertTrue(unsafe_sdist_path(name))

    def test_ordinary_member_path_is_safe(self) -> None:
        for name in ("simforge-0.2.0/pyproject.toml", "simforge-0.2.0/a:b"):
            with self.subTest(name=name):
                self.assertFalse(unsafe_sdist_path(name))


def valid_wheel_members() -> dict[str, bytes]:
    return {
        "simforge/__init__.py": b"# package\n",
        "simforge/__init__.pyi": b"# types\n",
        "simforge/py.typed": b"",
        "simforge/blender.py": b"# blender wrapper\n",
        "simforge/THIRD-PARTY-NOTICES.txt": b"Dependency notice\n",
        "simforge/_simforge.abi3.so": b"\x7fELF native\n",
        "simforge-0.2.0.dist-info/METADATA": (
            b"Metadata-Version: 2.4\nName: simforge\nVersion: 0.2.0\n"
            b"Requires-Python: >=3.10\n"
            b"Requires-Dist: pytest ; extra == 'test'\n"
            b"\n# SimForge\n"
        ),
        "simforge-0.2.0.dist-info/licenses/LICENSE-APACHE": b"Apache license\n",
        "simforge-0.2.0.dist-info/licenses/LICENSE-MIT": b"MIT license\n",
    }


class WheelInspectorTests(unittest.TestCase):
    def inspect(
        self, members: dict[str, bytes], forbidden_paths: tuple[str, ...] = ()
    ) -> None:
        with tempfile.TemporaryDirectory() as directory:
            archive = Path(directory) / "simforge-0.2.0.whl"
            make_wheel(archive, members, compression=zipfile.ZIP_STORED)
            with redirect_stdout(StringIO()):
                if forbidden_paths:
                    check_wheel(str(archive), forbidden_paths)
                else:
                    check_wheel(str(archive))

    def test_accepts_native_wheel(self) -> None:
        members = valid_wheel_members()
        members["simforge/"] = b""
        self.inspect(members)

    def test_rejects_empty_license_file(self) -> None:
        members = valid_wheel_members()
        members["simforge-0.2.0.dist-info/licenses/LICENSE-APACHE"] = b"\n"
        with self.assertRaisesRegex(PackageCheckError, "empty license files"):
            self.inspect(members)

    def test_rejects_missing_dependency_notice(self) -> None:
        members = valid_wheel_members()
        del members["simforge/THIRD-PARTY-NOTICES.txt"]
        with self.assertRaisesRegex(
            PackageCheckError, "missing required package/type files"
        ):
            self.inspect(members)

    def test_rejects_empty_dependency_notice(self) -> None:
        members = valid_wheel_members()
        members["simforge/THIRD-PARTY-NOTICES.txt"] = b" \n\t"
        with self.assertRaisesRegex(
            PackageCheckError, "wheel has an empty Python dependency notice"
        ):
            self.inspect(members)

    def test_rejects_wheel_without_required_package_files(self) -> None:
        for name in (
            "simforge/__init__.py",
            "simforge/__init__.pyi",
            "simforge/py.typed",
            "simforge/blender.py",
        ):
            with self.subTest(name=name):
                members = valid_wheel_members()
                del members[name]
                with self.assertRaisesRegex(PackageCheckError, f"missing .*{name}"):
                    self.inspect(members)

    def test_rejects_wheel_without_native_extension(self) -> None:
        members = valid_wheel_members()
        del members["simforge/_simforge.abi3.so"]
        members["simforge/_simforge_notes.txt"] = b"not a library\n"
        with self.assertRaisesRegex(PackageCheckError, "no native simforge._simforge"):
            self.inspect(members)

    def test_rejects_runtime_dependency(self) -> None:
        members = valid_wheel_members()
        key = "simforge-0.2.0.dist-info/METADATA"
        members[key] = members[key].replace(b"\n\n", b"\nRequires-Dist: numpy\n\n", 1)
        with self.assertRaisesRegex(
            PackageCheckError, "unexpected runtime dependencies"
        ):
            self.inspect(members)

    def test_rejects_raw_build_path_in_native_extension(self) -> None:
        root = "/tmp/build root with spaces"
        members = valid_wheel_members()
        members["simforge/_simforge.abi3.so"] += (
            f"\x00{root}/crates/simforge_native/src/lib.rs\x00".encode()
        )
        with self.assertRaisesRegex(PackageCheckError, "absolute build path") as caught:
            self.inspect(members, (root,))
        self.assertNotIn(root, str(caught.exception))

    def test_rejects_uri_escaped_build_path_in_sbom(self) -> None:
        root = "/tmp/build root with spaces"
        members = valid_wheel_members()
        members["simforge-0.2.0.dist-info/sboms/simforge_py.cyclonedx.json"] = (
            b'{"purl":"pkg:cargo/local?download_url=file://'
            b'/tmp/build%20root%20with%20spaces/crates/simforge_core"}'
        )
        with self.assertRaisesRegex(PackageCheckError, "absolute build path"):
            self.inspect(members, (root,))

    def test_rejects_build_path_across_member_chunks(self) -> None:
        root = "/tmp/build root"
        prefix = Path(root).as_uri().encode()
        split = (1 << 20) - len(prefix) + 4
        members = valid_wheel_members()
        members["simforge/_simforge.abi3.so"] = (
            b"x" * split + prefix + b"/src/lib.rs\x00"
        )
        with self.assertRaisesRegex(PackageCheckError, "absolute build path"):
            self.inspect(members, (root,))

    def test_path_component_boundary_avoids_prefix_collision(self) -> None:
        members = valid_wheel_members()
        members["simforge/_simforge.abi3.so"] += b"\x00/tmp/build-alpha/src/lib.rs\x00"
        members["simforge/_simforge.abi3.so"] += b"\x00/tmp/build root/src/lib.rs\x00"
        members["simforge-0.2.0.dist-info/sboms/simforge_py.cyclonedx.json"] = (
            b"file:///tmp/build%20root/crates/simforge_core"
        )
        self.inspect(members, ("/tmp/build-a",))
        self.inspect(members, ("/tmp/build",))

    def test_rejects_forbidden_path_in_member_name_without_echoing_it(self) -> None:
        root = "/tmp/build root"
        members = valid_wheel_members()
        members[f"{root}/data.bin"] = b"archive member name leak"
        with self.assertRaisesRegex(PackageCheckError, "archive member name") as caught:
            self.inspect(members, (root,))
        self.assertNotIn(root, str(caught.exception))

    def test_rejects_invalid_forbidden_paths(self) -> None:
        members = valid_wheel_members()
        for root in ("relative/build-root", "/"):
            with self.subTest(root=root), self.assertRaisesRegex(
                PackageCheckError, "absolute non-root paths"
            ) as caught:
                self.inspect(members, (root,))
            self.assertNotIn(root, str(caught.exception))

    def test_rejects_malformed_wheel(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "malformed.whl"
            path.write_bytes(b"not a zip archive")
            with self.assertRaisesRegex(PackageCheckError, "cannot read wheel"):
                wheel_members(str(path))

    def test_rejects_duplicate_wheel_member(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "duplicate.whl"
            with zipfile.ZipFile(path, "w") as archive:
                for name, contents in valid_wheel_members().items():
                    archive.writestr(name, contents)
                with self.assertWarnsRegex(UserWarning, "Duplicate name"):
                    archive.writestr("simforge/__init__.py", b"duplicate")
            with self.assertRaisesRegex(PackageCheckError, "duplicate archive path"):
                wheel_members(str(path))


class ShortReadStream:
    """Returns at most the next scheduled number of bytes per read."""

    def __init__(self, data: bytes, steps: list[int]) -> None:
        self.data = data
        self.steps = steps
        self.position = 0

    def read(self, size: int) -> bytes:
        step = self.steps.pop(0) if len(self.steps) > 1 else self.steps[0]
        chunk = self.data[self.position : self.position + min(size, step)]
        self.position += len(chunk)
        return chunk


class PathCheckingStreamTests(unittest.TestCase):
    def test_detects_root_at_eof_over_short_reads(self) -> None:
        root = "/tmp/build root"
        scanner = path_pattern((root,))
        self.assertIsNotNone(scanner)
        for suffix in (b"", b":", b"\n", b"\r", b"\t"):
            with self.subTest(suffix=suffix):
                stream = PathCheckingStream(
                    ShortReadStream(root.encode() + suffix, [1]),
                    scanner,
                    "native.so",
                )
                self.assertEqual(stream.read(0), b"")
                with self.assertRaisesRegex(PackageCheckError, "absolute build path"):
                    while stream.read(7):
                        pass

    def test_zero_read_mid_prefix_is_not_treated_as_eof(self) -> None:
        root = "/tmp/build root"
        scanner = path_pattern((root,))
        self.assertIsNotNone(scanner)
        source = ShortReadStream(root.encode() + b"/src/lib.rs", [len(root)])
        stream = PathCheckingStream(source, scanner, "native.so")
        self.assertEqual(stream.read(len(root)), root.encode())
        self.assertEqual(source.position, len(root))
        self.assertEqual(stream.read(0), b"")
        self.assertEqual(source.position, len(root))
        with self.assertRaisesRegex(PackageCheckError, "absolute build path"):
            stream.read(7)

    def test_detects_longest_escaped_uri_over_one_byte_reads_at_eof(self) -> None:
        root = "/tmp/build root with spaces"
        uri = Path(root).as_uri().encode("ascii")
        stream = PathCheckingStream(
            ShortReadStream(uri + b"/crates/simforge/src/lib.rs", [1]),
            path_pattern((root,)),
            "native.so",
        )
        with self.assertRaisesRegex(PackageCheckError, "absolute build path"):
            while stream.read(1):
                pass

    def test_negative_read_stays_within_one_scan_chunk(self) -> None:
        class ReadSizeStream:
            def __init__(self) -> None:
                self.sizes: list[int] = []

            def read(self, size: int) -> bytes:
                self.sizes.append(size)
                return b"x"

        source = ReadSizeStream()
        stream = PathCheckingStream(source, path_pattern(("/tmp/build",)), "native.so")
        self.assertEqual(stream.read(-1), b"x")
        self.assertEqual(len(source.sizes), 1)
        self.assertGreater(source.sizes[0], 0)
        self.assertLessEqual(source.sizes[0], 1024 * 1024)


class FingerprintBoundedTests(unittest.TestCase):
    def test_hashes_nonempty_notice_at_exact_limit_over_short_reads(self) -> None:
        stream = ShortReadStream(b"abc", [1])
        self.assertEqual(
            fingerprint_bounded(stream, 3, "wheel", "notice"),
            (3, hashlib.sha256(b"abc").digest()),
        )
        self.assertEqual(stream.position, 3)

    def test_rejects_one_byte_over_limit_and_reads_only_limit_plus_one(self) -> None:
        stream = ShortReadStream(b"abcdef", [1, 100])
        with self.assertRaisesRegex(PackageCheckError, "exceeds limit at notice"):
            fingerprint_bounded(stream, 3, "wheel", "notice")
        self.assertEqual(stream.position, 4)

    def test_rejects_whitespace_only_notice_over_short_reads(self) -> None:
        with self.assertRaisesRegex(
            PackageCheckError, "empty Python dependency notice: notice"
        ):
            fingerprint_bounded(ShortReadStream(b" \n\t", [1]), 3, "wheel", "notice")


class SkipBoundedTests(unittest.TestCase):
    def test_rejects_negative_byte_budget_even_for_empty_stream(self) -> None:
        with self.assertRaisesRegex(PackageCheckError, "exceeds limit"):
            skip_bounded(ShortReadStream(b"", [1]), -1, "sdist", "m")

    def test_accepts_data_exactly_at_the_limit_over_short_reads(self) -> None:
        self.assertEqual(skip_bounded(ShortReadStream(b"xxx", [1]), 3, "sdist", "m"), 3)

    def test_rejects_one_byte_over_the_limit_over_short_reads(self) -> None:
        with self.assertRaisesRegex(PackageCheckError, "exceeds limit at m"):
            skip_bounded(ShortReadStream(b"xxxx", [1]), 3, "sdist", "m")

    def test_consumes_at_most_one_byte_past_the_limit(self) -> None:
        stream = ShortReadStream(b"x" * 100, [2, 1000])
        with self.assertRaisesRegex(PackageCheckError, "exceeds limit"):
            skip_bounded(stream, 3, "sdist", "m")
        self.assertEqual(stream.position, 4)


class ArchiveBoundTests(unittest.TestCase):
    def archive_readers(self):
        return (
            ("wheel", make_wheel, wheel_members),
            ("sdist", make_sdist, sdist_members),
        )

    def check_pair(self, wheel, source):
        with tempfile.TemporaryDirectory() as directory:
            whl = Path(directory) / "simforge-0.2.0.whl"
            sdist = Path(directory) / "simforge-0.2.0.tar.gz"
            make_wheel(whl, wheel)
            make_sdist(sdist, source)
            with redirect_stdout(StringIO()):
                check_package(str(whl), str(sdist))

    def test_package_inspector_requires_matching_dependency_notices(self) -> None:
        wheel = valid_wheel_members()
        wheel["simforge/THIRD-PARTY-NOTICES.txt"] = b"Different notice\n"
        with self.assertRaisesRegex(PackageCheckError, "Python dependency notices differ"):
            self.check_pair(wheel, valid_members())

    def test_package_inspector_rejects_mixed_published_python_content(self) -> None:
        for name in ("__init__.py", "__init__.pyi", "blender.py", "py.typed"):
            with self.subTest(name=name):
                source = valid_members()
                source["crates/simforge_py/python/simforge/" + name] = b"other contents"
                with self.assertRaisesRegex(PackageCheckError, f"Python package file differs: {name}"):
                    self.check_pair(valid_wheel_members(), source)

    def test_package_inspector_rejects_mixed_metadata(self) -> None:
        cases = (
            ("README.md", b"# Older release\n", "README differs"),
            ("PKG-INFO", b"Version: 0.2.1\n", "versions differ"),
            ("PKG-INFO", b"Name: simforge\n\nVersion: 0.2.0", "one Version field"),
            ("PKG-INFO", b"Version: 0.2.0\nVersion: 0.2.0", "one Version field"),
            ("PKG-INFO", b"Version: \nName: simforge", "one Version field"),
        )
        for path, data, error in cases:
            with self.subTest(path=path, data=data):
                source = valid_members()
                source[path] = data
                with self.assertRaisesRegex(PackageCheckError, error):
                    self.check_pair(valid_wheel_members(), source)

    def test_package_inspector_accepts_readme_line_endings_and_ignores_unrelated_headers(self) -> None:
        wheel = valid_wheel_members()
        key = "simforge-0.2.0.dist-info/METADATA"
        before, _, _ = wheel[key].partition(b"\n\n")
        readme = b"# Example\nRequires-Dist: ordinary README text\n"
        wheel[key] = (before + b"\nX-Comment: wheel only\n\n" + readme + b"\n").replace(b"\n", b"\r\n")
        source = valid_members()
        source["README.md"] = readme
        self.check_pair(wheel, source)

    def test_package_inspector_rejects_forbidden_wheel_paths(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            wheel_path = Path(directory) / "simforge-0.2.0.whl"
            sdist_path = Path(directory) / "simforge-0.2.0.tar.gz"
            wheel_contents = valid_wheel_members()
            wheel_contents["simforge/_simforge.abi3.so"] += (
                b"\x00/tmp/build-root/src.rs\x00"
            )
            make_wheel(wheel_path, wheel_contents)
            make_sdist(sdist_path, valid_members())
            with self.assertRaisesRegex(PackageCheckError, "absolute build path"):
                with redirect_stdout(StringIO()):
                    check_package(
                        str(wheel_path), str(sdist_path), ("/tmp/build-root",)
                    )

    def test_member_count_cap_applies_to_wheel_and_sdist(self) -> None:
        for kind, maker, reader in self.archive_readers():
            with self.subTest(kind=kind), tempfile.TemporaryDirectory() as directory:
                path = Path(directory) / "archive"
                maker(path, {"one": b"1", "two": b"2"})
                with patch("scripts.check_python_package.MAX_ARCHIVE_MEMBERS", 1):
                    with self.assertRaisesRegex(PackageCheckError, "member limit"):
                        reader(str(path))

    def test_per_member_cap_applies_to_wheel_and_sdist(self) -> None:
        for kind, maker, reader in self.archive_readers():
            with self.subTest(kind=kind), tempfile.TemporaryDirectory() as directory:
                path = Path(directory) / "archive"
                maker(path, {"one": b"123"})
                with patch(
                    "scripts.check_python_package.MAX_MEMBER_UNCOMPRESSED_BYTES", 2
                ):
                    with self.assertRaisesRegex(PackageCheckError, "member exceeds"):
                        reader(str(path))

    def test_aggregate_cap_applies_to_wheel_and_sdist(self) -> None:
        for kind, maker, reader in self.archive_readers():
            with self.subTest(kind=kind), tempfile.TemporaryDirectory() as directory:
                path = Path(directory) / "archive"
                maker(path, {"one": b"12", "two": b"34"})
                with (
                    patch(
                        "scripts.check_python_package.MAX_MEMBER_UNCOMPRESSED_BYTES", 8
                    ),
                    patch(
                        "scripts.check_python_package.MAX_TOTAL_UNCOMPRESSED_BYTES", 3
                    ),
                ):
                    with self.assertRaisesRegex(
                        PackageCheckError, "aggregate uncompressed size limit"
                    ):
                        reader(str(path))

    def test_retains_only_contents_that_checks_read(self) -> None:
        large = b"x" * 4096
        wheel_kept = {
            "simforge-0.2.0.dist-info/METADATA": b"Name: simforge\n",
            "simforge-0.2.0.dist-info/licenses/LICENSE-MIT": b"MIT\n",
            "simforge-0.2.0.dist-info/licenses/LICENSE-APACHE": b"Apache\n",
            "simforge/THIRD-PARTY-NOTICES.txt": large,
            "simforge/__init__.py": large,
        }
        sdist_kept = {
            "LICENSE-MIT": b"MIT\n",
            "LICENSE-APACHE": b"Apache\n",
            "crates/simforge_py/python/simforge/THIRD-PARTY-NOTICES.txt": large,
            "crates/simforge_py/python/simforge/__init__.py": large,
        }
        for kind, maker, reader, prefix, kept, skipped in (
            (
                "wheel",
                make_wheel,
                wheel_members,
                "",
                wheel_kept,
                {
                    "simforge/_simforge.abi3.so": large,
                },
            ),
            (
                "sdist",
                make_sdist,
                sdist_members,
                "simforge-0.2.0/",
                sdist_kept,
                {
                    "crates/simforge_core/src/recipe.rs": large,
                    "Cargo.toml": b"[workspace]\n",
                },
            ),
        ):
            with self.subTest(kind=kind), tempfile.TemporaryDirectory() as directory:
                path = Path(directory) / "archive"
                members = {**kept, **skipped}
                maker(path, members)
                paths, contents = reader(str(path))
                self.assertEqual(paths, {prefix + name for name in members})
                self.assertEqual(set(contents), {prefix + name for name in kept})
                for name, data in kept.items():
                    expected = (
                        hashlib.sha256(data).digest()
                        if name.endswith(("THIRD-PARTY-NOTICES.txt", "__init__.py"))
                        else data
                    )
                    self.assertEqual(contents[prefix + name], expected)

    def test_limits_count_actual_bytes_of_unretained_members(self) -> None:
        for kind, maker, reader in self.archive_readers():
            with self.subTest(kind=kind), tempfile.TemporaryDirectory() as directory:
                path = Path(directory) / "archive"
                maker(path, {"big.so": b"x" * 64, "other.rs": b"y" * 64})
                with (
                    patch(
                        "scripts.check_python_package.MAX_MEMBER_UNCOMPRESSED_BYTES", 64
                    ),
                    patch(
                        "scripts.check_python_package.MAX_TOTAL_UNCOMPRESSED_BYTES", 127
                    ),
                ):
                    with self.assertRaisesRegex(
                        PackageCheckError, "aggregate uncompressed size limit"
                    ):
                        reader(str(path))
                with (
                    patch(
                        "scripts.check_python_package.MAX_MEMBER_UNCOMPRESSED_BYTES", 64
                    ),
                    patch(
                        "scripts.check_python_package.MAX_TOTAL_UNCOMPRESSED_BYTES", 128
                    ),
                ):
                    paths, contents = reader(str(path))
                self.assertEqual(len(paths), 2)
                self.assertEqual(contents, {})

    def test_zip_size_header_understating_data_fails_closed(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "understated.whl"
            make_wheel(path, {"one": b"123456"})
            data = bytearray(path.read_bytes())
            central = data.find(b"PK\x01\x02")
            self.assertGreaterEqual(central, 0)
            # The central directory's uncompressed-size field is at offset 24.
            data[central + 24 : central + 28] = (1).to_bytes(4, "little")
            path.write_bytes(data)
            with (
                patch("scripts.check_python_package.MAX_MEMBER_UNCOMPRESSED_BYTES", 4),
                patch("scripts.check_python_package.MAX_TOTAL_UNCOMPRESSED_BYTES", 8),
            ):
                with self.assertRaisesRegex(PackageCheckError, "Bad CRC-32"):
                    wheel_members(str(path))


if __name__ == "__main__":
    unittest.main()
