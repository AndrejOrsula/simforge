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

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from check_python_package import (  # noqa: E402
    PackageCheckError,
    check_package,
    check_sdist,
    check_wheel,
    fingerprint_bounded,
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
        "PKG-INFO": b"Name: simforge\n",
        "README.md": b"# SimForge\n",
    }
    for crate in _NATIVE_CRATES:
        members[f"crates/{crate}/Cargo.toml"] = b"[package]\n"
        members[f"crates/{crate}/src/lib.rs"] = b"// source\n"
    members.update(
        {
            "crates/simforge_core/src/catalog.rs": b"// catalog module\n",
            "crates/simforge_core/src/cancellation.rs": b"// cancellation module\n",
            "crates/simforge_core/src/error.rs": b"// error module\n",
            "crates/simforge_core/src/generation.rs": b"// generation module\n",
            "crates/simforge_core/src/recipe.rs": b"// recipe module\n",
            "crates/simforge_core/src/scene.rs": b"// scene module\n",
            "crates/simforge_core/src/seed.rs": b"// seed module\n",
            "crates/simforge_engine/src/engine.rs": b"// engine module\n",
            "crates/simforge_engine/src/verify.rs": b"// verify module\n",
            "crates/simforge_native/src/graph_eval.rs": b"// graph evaluator module\n",
            "crates/simforge_native/src/native_generator.rs": b"// native generator module\n",
            "crates/simforge_native/src/quality.rs": b"// quality module\n",
        }
    )
    members.update(
        {
            "crates/simforge_py/Cargo.lock": b"version = 4\n",
            "crates/simforge_py/python/simforge/__init__.py": b"# package\n",
            "crates/simforge_py/python/simforge/__init__.pyi": b"# types\n",
            "crates/simforge_py/python/simforge/blender.py": b"# blender wrapper\n",
            "crates/simforge_py/python/simforge/py.typed": b"",
            "crates/simforge_py/python/simforge/THIRD-PARTY-NOTICES.txt": (
                b"Dependency notice\n"
            ),
        }
    )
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
        with self.assertRaisesRegex(PackageCheckError, "missing expected native crate files"):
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
        for member in ("README.md", *(f"{python}/{name}" for name in names)):
            with self.subTest(member=member):
                members = valid_members()
                del members[member]
                with self.assertRaisesRegex(
                    PackageCheckError, f"missing required build/type files: {member}"
                ):
                    self.inspect(members)

    def test_rejects_empty_sdist_dependency_notice(self) -> None:
        members = valid_members()
        members[
            "crates/simforge_py/python/simforge/THIRD-PARTY-NOTICES.txt"
        ] = b" \n\t"
        with self.assertRaisesRegex(
            PackageCheckError, "sdist has an empty Python dependency notice"
        ):
            self.inspect(members)

    def test_rejects_missing_extracted_native_modules(self) -> None:
        for module in (
            "crates/simforge_core/src/catalog.rs",
            "crates/simforge_core/src/recipe.rs",
            "crates/simforge_engine/src/engine.rs",
            "crates/simforge_engine/src/verify.rs",
            "crates/simforge_native/src/graph_eval.rs",
            "crates/simforge_native/src/native_generator.rs",
            "crates/simforge_native/src/quality.rs",
        ):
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
            b"Metadata-Version: 2.4\nName: simforge\nRequires-Python: >=3.10\n"
            b"Requires-Dist: pytest ; extra == 'test'\n"
        ),
        "simforge-0.2.0.dist-info/licenses/LICENSE-APACHE": b"Apache license\n",
        "simforge-0.2.0.dist-info/licenses/LICENSE-MIT": b"MIT license\n",
    }


class WheelInspectorTests(unittest.TestCase):
    def inspect(self, members: dict[str, bytes]) -> None:
        with tempfile.TemporaryDirectory() as directory:
            archive = Path(directory) / "simforge-0.2.0.whl"
            with zipfile.ZipFile(archive, "w") as wheel:
                for name, contents in members.items():
                    wheel.writestr(name, contents)
            with redirect_stdout(StringIO()):
                check_wheel(str(archive))

    def test_accepts_native_wheel(self) -> None:
        self.inspect(valid_wheel_members())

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
        members["simforge-0.2.0.dist-info/METADATA"] += b"Requires-Dist: numpy\n"
        with self.assertRaisesRegex(PackageCheckError, "unexpected runtime dependencies"):
            self.inspect(members)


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
            fingerprint_bounded(
                ShortReadStream(b" \n\t", [1]), 3, "wheel", "notice"
            )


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
    def make_tar(self, path: Path, members: dict[str, bytes]) -> None:
        make_sdist(path, members)

    def make_zip(self, path: Path, members: dict[str, bytes]) -> None:
        with zipfile.ZipFile(path, "w", compression=zipfile.ZIP_DEFLATED) as archive:
            for name, contents in members.items():
                archive.writestr(name, contents)

    def test_package_inspector_requires_matching_dependency_notices(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            wheel_path = Path(directory) / "simforge-0.2.0.whl"
            sdist_path = Path(directory) / "simforge-0.2.0.tar.gz"
            wheel_members_fixture = valid_wheel_members()
            sdist_members_fixture = valid_members()
            self.make_zip(wheel_path, wheel_members_fixture)
            self.make_tar(sdist_path, sdist_members_fixture)
            with redirect_stdout(StringIO()):
                check_package(str(wheel_path), str(sdist_path))

            wheel_members_fixture["simforge/THIRD-PARTY-NOTICES.txt"] = (
                b"Different notice\n"
            )
            self.make_zip(wheel_path, wheel_members_fixture)
            with self.assertRaisesRegex(
                PackageCheckError, "Python dependency notices differ"
            ):
                with redirect_stdout(StringIO()):
                    check_package(str(wheel_path), str(sdist_path))

    def test_member_count_cap_applies_to_wheel_and_sdist(self) -> None:
        for kind, maker, reader in (
            ("wheel", self.make_zip, wheel_members),
            ("sdist", self.make_tar, sdist_members),
        ):
            with self.subTest(kind=kind), tempfile.TemporaryDirectory() as directory:
                path = Path(directory) / "archive"
                maker(path, {"one": b"1", "two": b"2"})
                with patch("check_python_package.MAX_ARCHIVE_MEMBERS", 1):
                    with self.assertRaisesRegex(PackageCheckError, "member limit"):
                        reader(str(path))

    def test_per_member_cap_applies_to_wheel_and_sdist(self) -> None:
        for kind, maker, reader in (
            ("wheel", self.make_zip, wheel_members),
            ("sdist", self.make_tar, sdist_members),
        ):
            with self.subTest(kind=kind), tempfile.TemporaryDirectory() as directory:
                path = Path(directory) / "archive"
                maker(path, {"one": b"123"})
                with patch("check_python_package.MAX_MEMBER_UNCOMPRESSED_BYTES", 2):
                    with self.assertRaisesRegex(PackageCheckError, "member exceeds"):
                        reader(str(path))

    def test_aggregate_cap_applies_to_wheel_and_sdist(self) -> None:
        for kind, maker, reader in (
            ("wheel", self.make_zip, wheel_members),
            ("sdist", self.make_tar, sdist_members),
        ):
            with self.subTest(kind=kind), tempfile.TemporaryDirectory() as directory:
                path = Path(directory) / "archive"
                maker(path, {"one": b"12", "two": b"34"})
                with (
                    patch("check_python_package.MAX_MEMBER_UNCOMPRESSED_BYTES", 8),
                    patch("check_python_package.MAX_TOTAL_UNCOMPRESSED_BYTES", 3),
                ):
                    with self.assertRaisesRegex(
                        PackageCheckError, "aggregate uncompressed size limit"
                    ):
                        reader(str(path))

    def test_retains_only_contents_that_checks_read(self) -> None:
        large = b"x" * 4096
        wheel = {
            "simforge/_simforge.abi3.so": large,
            "simforge/__init__.py": b"# package\n",
            "simforge-0.2.0.dist-info/METADATA": b"Name: simforge\n",
            "simforge-0.2.0.dist-info/licenses/LICENSE-MIT": b"MIT\n",
            "simforge-0.2.0.dist-info/licenses/LICENSE-APACHE": b"Apache\n",
            "simforge/THIRD-PARTY-NOTICES.txt": large,
        }
        sdist = {
            "crates/simforge_core/src/recipe.rs": large,
            "Cargo.toml": b"[workspace]\n",
            "LICENSE-MIT": b"MIT\n",
            "LICENSE-APACHE": b"Apache\n",
            "crates/simforge_py/python/simforge/THIRD-PARTY-NOTICES.txt": large,
        }
        for kind, maker, reader, members, prefix, kept in (
            (
                "wheel",
                self.make_zip,
                wheel_members,
                wheel,
                "",
                {
                    "simforge-0.2.0.dist-info/METADATA",
                    "simforge-0.2.0.dist-info/licenses/LICENSE-MIT",
                    "simforge-0.2.0.dist-info/licenses/LICENSE-APACHE",
                    "simforge/THIRD-PARTY-NOTICES.txt",
                },
            ),
            (
                "sdist",
                self.make_tar,
                sdist_members,
                sdist,
                "simforge-0.2.0/",
                {
                    "simforge-0.2.0/LICENSE-MIT",
                    "simforge-0.2.0/LICENSE-APACHE",
                    "simforge-0.2.0/crates/simforge_py/python/simforge/THIRD-PARTY-NOTICES.txt",
                },
            ),
        ):
            with self.subTest(kind=kind), tempfile.TemporaryDirectory() as directory:
                path = Path(directory) / "archive"
                maker(path, members)
                paths, contents = reader(str(path))
                self.assertEqual(paths, {prefix + name for name in members})
                self.assertEqual(set(contents), kept)
                for name in kept:
                    content = members[name.removeprefix(prefix)]
                    if name.endswith("THIRD-PARTY-NOTICES.txt"):
                        self.assertEqual(contents[name], hashlib.sha256(content).digest())
                    else:
                        self.assertEqual(contents[name], content)

    def test_limits_count_actual_bytes_of_unretained_members(self) -> None:
        for kind, maker, reader in (
            ("wheel", self.make_zip, wheel_members),
            ("sdist", self.make_tar, sdist_members),
        ):
            with self.subTest(kind=kind), tempfile.TemporaryDirectory() as directory:
                path = Path(directory) / "archive"
                maker(path, {"big.so": b"x" * 64, "other.rs": b"y" * 64})
                with (
                    patch("check_python_package.MAX_MEMBER_UNCOMPRESSED_BYTES", 64),
                    patch("check_python_package.MAX_TOTAL_UNCOMPRESSED_BYTES", 127),
                ):
                    with self.assertRaisesRegex(
                        PackageCheckError, "aggregate uncompressed size limit"
                    ):
                        reader(str(path))
                with (
                    patch("check_python_package.MAX_MEMBER_UNCOMPRESSED_BYTES", 64),
                    patch("check_python_package.MAX_TOTAL_UNCOMPRESSED_BYTES", 128),
                ):
                    paths, contents = reader(str(path))
                self.assertEqual(len(paths), 2)
                self.assertEqual(contents, {})

    def test_zip_size_header_understating_data_fails_closed(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "understated.whl"
            self.make_zip(path, {"one": b"123456"})
            data = bytearray(path.read_bytes())
            central = data.find(b"PK\x01\x02")
            self.assertGreaterEqual(central, 0)
            # The central directory's uncompressed-size field is at offset 24.
            data[central + 24 : central + 28] = (1).to_bytes(4, "little")
            path.write_bytes(data)
            with (
                patch("check_python_package.MAX_MEMBER_UNCOMPRESSED_BYTES", 4),
                patch("check_python_package.MAX_TOTAL_UNCOMPRESSED_BYTES", 8),
            ):
                with self.assertRaisesRegex(PackageCheckError, "Bad CRC-32"):
                    wheel_members(str(path))


if __name__ == "__main__":
    unittest.main()
