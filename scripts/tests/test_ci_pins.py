"""Check locked CI dependencies and hosted runner workflows."""

from __future__ import annotations

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LOCK = ROOT / ".github/ci-requirements.txt"
INPUT = ROOT / ".github/ci-requirements.in"
PYTHON_WORKFLOW = ROOT / ".github/workflows/python.yml"
WEB_WORKFLOW = ROOT / ".github/workflows/web.yml"
WORKFLOW_DIR = ROOT / ".github/workflows"
ALLOWED_RUNNERS = {"ubuntu-24.04", "ubuntu-latest"}

PINNED = re.compile(r"^(?P<name>[A-Za-z0-9._-]+)==[^\s;\\]+(?:\s*;[^\\]+)?\s*$")


def lock_entries(text: str) -> dict[str, list[str]]:
    """Map locked packages to hashes after joining continuation lines."""
    entries: dict[str, list[str]] = {}
    for logical in re.sub(r"\\\n", " ", text).splitlines():
        logical = logical.strip()
        if not logical or logical.startswith("#"):
            continue
        requirement, *hashes = logical.split("--hash=")
        match = PINNED.fullmatch(requirement.strip())
        if match is None:
            raise AssertionError(f"not an exact pin: {requirement.strip()}")
        name = re.sub(r"[-_.]+", "-", match["name"]).lower()
        entries.setdefault(name, []).extend(value.split()[0] for value in hashes)
    return entries


class LockTest(unittest.TestCase):
    def test_every_entry_is_exact_and_hashed(self) -> None:
        entries = lock_entries(LOCK.read_text(encoding="utf-8"))
        self.assertTrue(entries)
        for name, hashes in entries.items():
            with self.subTest(package=name):
                self.assertTrue(hashes)
                for value in hashes:
                    self.assertRegex(value, r"^sha256:[0-9a-f]{64}$")

    def test_parser_rejects_loose_or_unhashed_entries(self) -> None:
        with self.assertRaisesRegex(AssertionError, "not an exact pin"):
            lock_entries("pytest>=9 --hash=sha256:" + "0" * 64 + "\n")
        self.assertEqual(lock_entries("pytest==9.0\n"), {"pytest": []})

    def test_lock_covers_every_declared_tool(self) -> None:
        declared = {
            re.sub(r"[-_.]+", "-", re.split(r"[=<>~!; ]", line.strip())[0]).lower()
            for line in INPUT.read_text(encoding="utf-8").splitlines()
            if line.strip() and not line.startswith("#")
        }
        self.assertLessEqual(
            {
                "build",
                "maturin",
                "numpy",
                "pytest",
                "scipy",
                "trimesh",
                "usd-core",
            },
            declared,
        )
        self.assertLessEqual(
            declared, set(lock_entries(LOCK.read_text(encoding="utf-8")))
        )
        self.assertNotIn("networkx", declared)


class PythonWorkflowTest(unittest.TestCase):
    def setUp(self) -> None:
        self.text = PYTHON_WORKFLOW.read_text(encoding="utf-8")

    def test_only_the_lock_or_the_built_wheel_is_installed(self) -> None:
        installs = re.findall(r"-m pip install ([^\n]*)", self.text)
        self.assertTrue(installs)
        for arguments in installs:
            with self.subTest(arguments=arguments):
                locked = (
                    "--require-hashes" in arguments
                    and "--only-binary=:all:" in arguments
                    and ".github/ci-requirements.txt" in arguments
                )
                built_wheel = (
                    arguments.startswith("--no-deps") and "/dist/*.whl" in arguments
                )
                self.assertTrue(locked or built_wheel)

    def test_package_build_uses_the_locked_backend(self) -> None:
        builds = re.findall(
            r"(?m)^\s*python (?:-m build|scripts/build_python_package\.py)\b[^\n]*",
            self.text,
        )
        self.assertEqual(len(builds), 1)
        self.assertIn("scripts/build_python_package.py", builds[0].split())
        self.assertIn("--no-isolation", builds[0].split())

    def test_openusd_is_available_before_discovered_tests(self) -> None:
        self.assertIn("-m unittest discover -s scripts/tests", self.text)
        self.assertLess(
            self.text.index("import pxr.Usd"), self.text.index("unittest discover")
        )


class HostedWorkflowTest(unittest.TestCase):
    def test_workflows_use_an_allowed_official_runner(self) -> None:
        workflows = sorted(
            workflow
            for pattern in ("*.yml", "*.yaml")
            for workflow in WORKFLOW_DIR.glob(pattern)
        )
        self.assertTrue(workflows, "the workflow directory contains workflows")
        for workflow in workflows:
            text = workflow.read_text(encoding="utf-8")
            runners = re.findall(r"(?m)^\s*runs-on:\s*(.*?)\s*$", text)
            self.assertTrue(runners, workflow.name)
            for runner in runners:
                with self.subTest(workflow=workflow.name, runner=runner):
                    self.assertIn(runner, ALLOWED_RUNNERS)

    def test_browser_uses_the_locked_playwright_version(self) -> None:
        workflow = WEB_WORKFLOW.read_text(encoding="utf-8")
        self.assertIn("npm ci", workflow)
        self.assertIn("playwright-core install --with-deps chromium", workflow)
        self.assertIn("playwright-core/browsers.json", workflow)


if __name__ == "__main__":
    unittest.main()
