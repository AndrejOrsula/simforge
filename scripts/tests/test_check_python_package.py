"""Regression checks for the native-only nested Python sdist closure."""

from __future__ import annotations

import sys
import tarfile
import tempfile
import unittest
from io import BytesIO
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from check_python_package import PackageCheckError, check_sdist  # noqa: E402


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


if __name__ == "__main__":
    unittest.main()
