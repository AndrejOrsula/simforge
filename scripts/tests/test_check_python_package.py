"""Regression checks for the native-only nested Python sdist closure."""

from __future__ import annotations

import sys
import tarfile
import tempfile
import unittest
import zipfile
from io import BytesIO
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from check_python_package import (  # noqa: E402
    PackageCheckError,
    check_sdist,
    sdist_members,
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
            "crates/simforge_py/python/simforge/py.typed": b"",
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

    def test_rejects_unsafe_tar_member(self) -> None:
        members = valid_members()
        members["../outside"] = b"unsafe\n"
        with self.assertRaisesRegex(PackageCheckError, "unsafe archive path"):
            self.inspect(members)


class ArchiveBoundTests(unittest.TestCase):
    def make_tar(self, path: Path, members: dict[str, bytes]) -> None:
        make_sdist(path, members)

    def make_zip(self, path: Path, members: dict[str, bytes]) -> None:
        with zipfile.ZipFile(path, "w", compression=zipfile.ZIP_DEFLATED) as archive:
            for name, contents in members.items():
                archive.writestr(name, contents)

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
