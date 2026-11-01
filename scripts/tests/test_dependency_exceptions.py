"""Adversarial checks for the narrowly scoped cargo-deny exception."""

from __future__ import annotations

import importlib.util
import sys
import tempfile
import types
import unittest
from pathlib import Path
from typing import Any
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from check_dependency_exceptions import (  # noqa: E402
    ADVISORY,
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


def fixtures() -> tuple[dict[str, Any], dict[str, Any], dict[str, Any]]:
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
    root_lock = {"version": 4, "package": [paste, pulp]}
    python_lock = {
        "version": 4,
        "package": [package("simforge_py", "0.2.0"), package("serde", "1.0.229")],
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
    return root_lock, python_lock, deny


class DependencyExceptionTests(unittest.TestCase):
    def test_accepts_exact_graph_and_source_disambiguated_dependency(self) -> None:
        root_lock, python_lock, deny = fixtures()
        root_lock["package"][1]["dependencies"] = [
            f"paste {PASTE_VERSION} ({REGISTRY})"
        ]
        validate(root_lock, python_lock, deny)

    def test_unrelated_package_changes_do_not_fail(self) -> None:
        root_lock, python_lock, deny = fixtures()
        root_lock["package"].append(
            package("unrelated", "9.8.7", dependencies=["serde"])
        )
        validate(root_lock, python_lock, deny)

    def test_rejects_additional_direct_parent(self) -> None:
        root_lock, python_lock, deny = fixtures()
        root_lock["package"].append(
            package("unexpected-parent", "1.0.0", dependencies=["paste"])
        )
        with self.assertRaisesRegex(GuardError, "exactly one direct parent"):
            validate(root_lock, python_lock, deny)

    def test_rejects_wrong_paste_dependency_version_disambiguator(self) -> None:
        root_lock, python_lock, deny = fixtures()
        root_lock["package"][1]["dependencies"] = ["paste 1.0.14"]
        with self.assertRaisesRegex(GuardError, "unexpected version"):
            validate(root_lock, python_lock, deny)

    def test_rejects_wrong_paste_dependency_source_disambiguator(self) -> None:
        root_lock, python_lock, deny = fixtures()
        root_lock["package"][1]["dependencies"] = [
            "paste 1.0.15 (git+https://example.invalid)"
        ]
        with self.assertRaisesRegex(GuardError, "unexpected source"):
            validate(root_lock, python_lock, deny)

    def test_rejects_paste_package_version_source_and_checksum_drift(self) -> None:
        mutations = (
            ("version", "1.0.14", "version must be"),
            ("source", "git+https://example.invalid", "crates.io registry"),
            ("checksum", "0" * 64, "checksum changed"),
        )
        for field, value, message in mutations:
            with self.subTest(field=field):
                root_lock, python_lock, deny = fixtures()
                root_lock["package"][0][field] = value
                with self.assertRaisesRegex(GuardError, message):
                    validate(root_lock, python_lock, deny)

    def test_rejects_pulp_version_source_and_checksum_drift(self) -> None:
        mutations = (
            ("version", "0.22.2", "version must be"),
            ("source", "git+https://example.invalid", "crates.io registry"),
            ("checksum", "0" * 64, "checksum changed"),
        )
        for field, value, message in mutations:
            with self.subTest(field=field):
                root_lock, python_lock, deny = fixtures()
                root_lock["package"][1][field] = value
                with self.assertRaisesRegex(GuardError, message):
                    validate(root_lock, python_lock, deny)

    def test_rejects_python_lock_contamination(self) -> None:
        root_lock, python_lock, deny = fixtures()
        python_lock["package"].append(
            package("paste", PASTE_VERSION, source=REGISTRY, checksum=PASTE_CHECKSUM)
        )
        with self.assertRaisesRegex(GuardError, "paste must remain absent"):
            validate(root_lock, python_lock, deny)

    def test_rejects_unrelated_or_multiple_advisory_ignores(self) -> None:
        for ignored in (
            [{"id": "RUSTSEC-OTHER", "reason": "unrelated"}],
            [
                {"id": ADVISORY, "reason": "bounded"},
                {"id": "RUSTSEC-OTHER", "reason": "unrelated"},
            ],
        ):
            with self.subTest(ignored=ignored):
                root_lock, python_lock, deny = fixtures()
                deny["advisories"]["ignore"] = ignored
                with self.assertRaisesRegex(GuardError, "must contain only"):
                    validate(root_lock, python_lock, deny)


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
