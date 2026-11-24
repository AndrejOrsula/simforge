"""Check legacy source and runtime records against a temporary Git repository."""
from __future__ import annotations

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from scripts.check_legacy_migration import (
    REFERENCE_MOUNT, RUNTIME, assert_provenance, assert_runtime, reference_source_root, source_blobs,
)


def git(repo: Path, *args: str) -> str:
    return subprocess.run(["git", "-C", str(repo), *args], check=True, capture_output=True, text=True).stdout.strip()


class LegacyProvenanceTests(unittest.TestCase):
    def setUp(self) -> None:
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.repo = Path(temporary.name)
        (self.repo / "simforge").mkdir()
        (self.repo / "simforge" / "__init__.py").write_text("VERSION = '0.4.0'\n", encoding="utf-8")
        (self.repo / "pyproject.toml").write_bytes(b"[project]\nname = 'simforge'\n")
        git(self.repo, "init", "-q")
        git(self.repo, "add", ".")
        git(self.repo, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "-m", "fixture")
        self.revision = git(self.repo, "rev-parse", "HEAD")

    def record(self, blobs: dict[str, str] | None = None, **legacy_api: object) -> dict:
        api = {"module_file": f"{REFERENCE_MOUNT}/simforge/__init__.py", "source_root": REFERENCE_MOUNT,
               "blender_version": RUNTIME["blender"], "python_version": RUNTIME["python"],
               "source_blobs": source_blobs(self.repo) if blobs is None else blobs}
        api.update(legacy_api)
        return {"legacy_api": api}

    def test_source_blobs_are_git_blob_ids_of_every_file_outside_git(self) -> None:
        (self.repo / "simforge" / "__pycache__").mkdir()
        (self.repo / "simforge" / "__pycache__" / "x.pyc").write_bytes(b"\0")
        expected = {path: git(self.repo, "hash-object", path) for path in ("pyproject.toml", "simforge/__init__.py")}
        self.assertEqual(source_blobs(self.repo), expected)

    def test_a_record_of_the_mounted_revision_passes(self) -> None:
        assert_provenance(self.record(), self.repo, self.revision)

    def test_a_changed_missing_or_extra_source_file_fails(self) -> None:
        blobs = source_blobs(self.repo)
        changed = dict(blobs, **{"simforge/__init__.py": "0" * 40})
        missing = {key: value for key, value in blobs.items() if key != "pyproject.toml"}
        extra = dict(blobs, **{"simforge/shadow.py": "1" * 40})
        cases = (("changed", changed, "simforge/__init__.py"), ("missing", missing, "pyproject.toml"), ("extra", extra, "simforge/shadow.py"))
        for label, record, named in cases:
            with self.subTest(label), self.assertRaisesRegex(AssertionError, f"tracked sources of {self.revision}: \\['{named}'\\]"):
                assert_provenance(self.record(record), self.repo, self.revision)

    def test_a_module_outside_the_reference_mount_fails(self) -> None:
        for field, value in (("module_file", "/usr/lib/python3/site-packages/simforge/__init__.py"), ("source_root", "/usr/lib")):
            with self.subTest(field), self.assertRaisesRegex(AssertionError, "reference mount"):
                assert_provenance(self.record(**{field: value}), self.repo, self.revision)

    def test_a_recorded_runtime_other_than_the_pinned_one_fails(self) -> None:
        for field, value in (("blender_version", "4.5.8"), ("python_version", "3.13.16")):
            with self.subTest(field), self.assertRaisesRegex(AssertionError, "runtime"):
                assert_provenance(self.record(**{field: value}), self.repo, self.revision)

    def test_the_producer_runtime_check_accepts_only_the_pinned_versions(self) -> None:
        assert_runtime((5, 2, 2), (3, 13, 17))
        for blender, python in (((5, 2, 1), (3, 13, 17)), ((5, 2, 2), (3, 13, 16)), ((4, 5, 8), (3, 11, 9))):
            with self.subTest(blender=blender, python=python), self.assertRaisesRegex(RuntimeError, "runtime"):
                assert_runtime(blender, python)

    def test_the_producer_imports_only_from_the_reference_mount(self) -> None:
        mounted = Path(REFERENCE_MOUNT) / "simforge" / "__init__.py"
        self.assertEqual(reference_source_root(mounted), Path(REFERENCE_MOUNT))
        with self.assertRaisesRegex(RuntimeError, "must be imported from"):
            reference_source_root(Path("/usr/lib/python3/site-packages/simforge/__init__.py"))

    def test_launcher_works_outside_the_checkout(self) -> None:
        root = Path(__file__).resolve().parents[2]
        with tempfile.TemporaryDirectory() as outside_checkout:
            result = subprocess.run(
                [sys.executable, str(root / "scripts" / "check_legacy_migration.py"), "--help"],
                cwd=outside_checkout,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertIn("legacy-produce", result.stdout)
            self.assertIn("validate", result.stdout)


if __name__ == "__main__":
    unittest.main()
