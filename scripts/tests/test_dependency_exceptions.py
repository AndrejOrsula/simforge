"""Adversarial checks for the narrowly scoped cargo-deny exception (Blender lock only)."""

from __future__ import annotations

import importlib.util
import sys
import tempfile
import types
import unittest
from pathlib import Path
from typing import Any
from unittest.mock import patch
import contextlib
import io

sys.path.insert(0, str(Path(__file__).absolute().parents[1]))

import check_dependency_exceptions as guard_module  # noqa: E402
from check_dependency_exceptions import (  # noqa: E402
    ADVISORY,
    BLENDER_LOCK,
    PORTABLE_LOCKS,
    PASTE_CHECKSUM,
    PASTE_VERSION,
    PULP_CHECKSUM,
    PULP_VERSION,
    REGISTRY,
    GuardError,
    validate,
)


def package(name: str, version: str, **fields: Any) -> dict[str, Any]:
    return {"name": name, "version": version, **fields}


def fixtures() -> tuple[dict[str, Any], dict[str, dict[str, Any]], dict[str, Any]]:
    paste = package(
        "paste",
        PASTE_VERSION,
        source=REGISTRY,
        checksum=PASTE_CHECKSUM,
    )
    pulp = package(
        "pulp",
        PULP_VERSION,
        source=REGISTRY,
        checksum=PULP_CHECKSUM,
        dependencies=["paste"],
    )
    blender_lock = {"version": 4, "package": [paste, pulp]}
    portable_locks = {
        "Cargo.lock": {
            "version": 4,
            "package": [package("simforge", "0.2.0"), package("serde", "1.0.229")],
        },
        "crates/simforge_py/Cargo.lock": {
            "version": 4,
            "package": [package("simforge_py", "0.2.0"), package("serde", "1.0.229")],
        },
    }
    deny = {
        "advisories": {
            "ignore": [
                {
                    "id": ADVISORY,
                    "reason": "Remove when the compatible upstream graph no longer uses paste.",
                }
            ]
        }
    }
    return blender_lock, portable_locks, deny


class DependencyExceptionTests(unittest.TestCase):
    def test_accepts_exact_graph_and_source_disambiguated_dependency(self) -> None:
        blender_lock, portable_locks, deny = fixtures()
        blender_lock["package"][1]["dependencies"] = [
            f"paste {PASTE_VERSION} ({REGISTRY})"
        ]
        validate(blender_lock, portable_locks, deny)

    def test_unrelated_package_changes_do_not_fail(self) -> None:
        blender_lock, portable_locks, deny = fixtures()
        blender_lock["package"].append(
            package("unrelated", "9.8.7", dependencies=["serde"])
        )
        validate(blender_lock, portable_locks, deny)

    def test_rejects_additional_direct_parent(self) -> None:
        blender_lock, portable_locks, deny = fixtures()
        blender_lock["package"].append(
            package("unexpected-parent", "1.0.0", dependencies=["paste"])
        )
        with self.assertRaisesRegex(GuardError, "exactly one direct parent"):
            validate(blender_lock, portable_locks, deny)

    def test_rejects_wrong_paste_dependency_disambiguator(self) -> None:
        cases = (
            ("paste 1.0.14", "unexpected version"),
            ("paste 1.0.15 (git+https://example.invalid)", "unexpected source"),
        )
        for dependency, message in cases:
            with self.subTest(dependency=dependency):
                blender_lock, portable_locks, deny = fixtures()
                blender_lock["package"][1]["dependencies"] = [dependency]
                with self.assertRaisesRegex(GuardError, message):
                    validate(blender_lock, portable_locks, deny)

    def test_rejects_paste_and_pulp_version_source_and_checksum_drift(self) -> None:
        mutations = (
            (0, "version", "1.0.14", "version must be"),
            (1, "version", "0.22.2", "version must be"),
            (0, "source", "git+https://example.invalid", "crates.io registry"),
            (1, "source", "git+https://example.invalid", "crates.io registry"),
            (0, "checksum", "0" * 64, "checksum changed"),
            (1, "checksum", "0" * 64, "checksum changed"),
        )
        for index, field, value, message in mutations:
            with self.subTest(package=index, field=field):
                blender_lock, portable_locks, deny = fixtures()
                blender_lock["package"][index][field] = value
                with self.assertRaisesRegex(GuardError, message):
                    validate(blender_lock, portable_locks, deny)

    def test_rejects_portable_lock_contamination(self) -> None:
        for label in ("Cargo.lock", "crates/simforge_py/Cargo.lock"):
            for contamination in ("package", "reference"):
                with self.subTest(label=label, contamination=contamination):
                    blender_lock, portable_locks, deny = fixtures()
                    packages = portable_locks[label]["package"]
                    if contamination == "package":
                        packages.append(
                            package(
                                "paste",
                                PASTE_VERSION,
                                source=REGISTRY,
                                checksum=PASTE_CHECKSUM,
                            )
                        )
                    else:
                        packages[0]["dependencies"] = ["paste"]
                    with self.assertRaisesRegex(
                        GuardError, f"^{label}: paste must remain absent"
                    ):
                        validate(blender_lock, portable_locks, deny)

    def test_rejects_unrelated_or_multiple_advisory_ignores(self) -> None:
        for ignored in (
            [{"id": "RUSTSEC-OTHER", "reason": "unrelated"}],
            [
                {"id": ADVISORY, "reason": "bounded"},
                {"id": "RUSTSEC-OTHER", "reason": "unrelated"},
            ],
        ):
            with self.subTest(ignored=ignored):
                blender_lock, portable_locks, deny = fixtures()
                deny["advisories"]["ignore"] = ignored
                with self.assertRaisesRegex(GuardError, "must contain only"):
                    validate(blender_lock, portable_locks, deny)

    def test_rejects_malformed_package_and_dependency_lists(self) -> None:
        cases = (
            (
                lambda lock: lock.__setitem__("package", "paste"),
                "no valid package list",
            ),
            (lambda lock: lock["package"].append("paste"), "no valid package list"),
            (
                lambda lock: lock["package"][1].__setitem__("dependencies", "paste"),
                "dependencies",
            ),
        )
        for index, (mutate, message) in enumerate(cases):
            with self.subTest(case=index):
                blender_lock, portable_locks, deny = fixtures()
                mutate(blender_lock)
                with self.assertRaisesRegex(GuardError, message):
                    validate(blender_lock, portable_locks, deny)

    def test_rejects_malformed_advisory_ignore_entries(self) -> None:
        for entry in (
            {"id": ADVISORY, "reason": "bounded", "extra": "field"},
            {"id": ADVISORY, "reason": 7},
            {"id": ADVISORY, "reason": "   "},
        ):
            with self.subTest(entry=entry):
                blender_lock, portable_locks, deny = fixtures()
                deny["advisories"]["ignore"] = [entry]
                with self.assertRaisesRegex(GuardError, "must contain only"):
                    validate(blender_lock, portable_locks, deny)


class RepositoryCheckTests(unittest.TestCase):
    def test_reads_the_blender_lock_each_portable_lock_and_deny_from_the_root(
        self,
    ) -> None:
        blender_lock, portable_locks, deny = fixtures()
        root = Path("/repository")
        files = {root / BLENDER_LOCK: blender_lock, root / "deny.toml": deny}
        files.update({root / label: portable_locks[label] for label in PORTABLE_LOCKS})
        read: list[Path] = []

        def read_toml(path: Path) -> dict[str, Any]:
            read.append(path)
            return files[path]

        with patch.object(guard_module, "read_toml", read_toml):
            guard_module.check_repository(root)
        self.assertEqual(sorted(read), sorted(files))
        files[root / PORTABLE_LOCKS[0]]["package"].append(package("paste", "1.0.15"))
        with patch.object(guard_module, "read_toml", read_toml):
            with self.assertRaisesRegex(GuardError, "paste must remain absent"):
                guard_module.check_repository(root)

    def test_main_reports_the_outcome_and_exit_status(self) -> None:
        stdout, stderr = io.StringIO(), io.StringIO()
        roots: list[Path] = []
        with patch.object(guard_module, "check_repository", roots.append):
            with contextlib.redirect_stdout(stdout):
                self.assertEqual(guard_module.main(), 0)
        self.assertTrue(
            (roots[0] / BLENDER_LOCK).is_file(), "main checks the repository root"
        )
        self.assertIn(f"bounded to registry paste {PASTE_VERSION}", stdout.getvalue())

        def fail(root: Path) -> None:
            raise GuardError("broken lock")

        with patch.object(guard_module, "check_repository", fail):
            with contextlib.redirect_stderr(stderr):
                self.assertEqual(guard_module.main(), 1)
        self.assertEqual(stderr.getvalue(), "dependency exception guard: broken lock\n")


class TomlParserSelectionTests(unittest.TestCase):
    def test_namespace_tomli_without_loads_is_a_guard_error(self) -> None:
        # An empty `tomli` directory imports as a namespace package without `loads`.
        script = Path(__file__).resolve().parents[1] / "check_dependency_exceptions.py"
        namespace_tomli = types.ModuleType("tomli")
        namespace_tomli.__path__ = []
        with patch.dict(sys.modules, {"tomllib": None, "tomli": namespace_tomli}):
            spec = importlib.util.spec_from_file_location("guard_without_toml", script)
            assert spec is not None and spec.loader is not None
            guard = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(guard)
        with tempfile.TemporaryDirectory() as root:
            with self.assertRaisesRegex(guard.GuardError, "tomli"):
                guard.check_repository(Path(root))


if __name__ == "__main__":
    unittest.main()
