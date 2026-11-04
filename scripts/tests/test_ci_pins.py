"""Every third-party download in CI is pinned and hash-verified."""

from __future__ import annotations

import re
import stat
import tempfile
import unittest
import zipfile
from pathlib import Path

from scripts.ci_extract_zip import extract

ROOT = Path(__file__).resolve().parents[2]
LOCK = ROOT / ".github/ci-requirements.txt"
INPUT = ROOT / ".github/ci-requirements.in"
PYTHON_WORKFLOW = ROOT / ".github/workflows/python.yml"
WEB_WORKFLOW = ROOT / ".github/workflows/web.yml"
BOOTSTRAP = ROOT / "scripts/ci_bootstrap_tools.sh"

PINNED = re.compile(r"^(?P<name>[A-Za-z0-9._-]+)==[^\s;\\]+(?:\s*;[^\\]+)?\s*$")


def lock_entries(text: str) -> dict[str, list[str]]:
    """Map each locked package to its hashes; the lock's continuation lines are joined first."""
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
                "networkx",
                "numpy",
                "pytest",
                "scipy",
                "tomli",
                "trimesh",
                "usd-core",
            },
            declared,
        )
        self.assertLessEqual(
            declared, set(lock_entries(LOCK.read_text(encoding="utf-8")))
        )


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
        self.assertIn("-m build --no-isolation", self.text)
        self.assertNotRegex(self.text, r"-m build (?!--no-isolation)")

    def test_reader_tests_run_and_openusd_cases_cannot_skip(self) -> None:
        self.assertIn("scripts.tests.test_validate_assets", self.text)
        self.assertIn("scripts.tests.test_validate_primitives", self.text)
        self.assertLess(
            self.text.index("import pxr"), self.text.index("test_validate_assets")
        )


class ChromiumTest(unittest.TestCase):
    def test_each_architecture_pins_its_archive(self) -> None:
        bootstrap = BOOTSTRAP.read_text(encoding="utf-8")
        self.assertEqual(
            len(re.findall(r"chromium_sha256=[0-9a-f]{64}\n", bootstrap)), 2
        )
        self.assertIn(
            'sha256sum --check --strict "$CI_ROOT/tools/chromium.sha256"', bootstrap
        )

    def test_workflow_uses_the_pinned_browser_and_matches_playwright(self) -> None:
        workflow = WEB_WORKFLOW.read_text(encoding="utf-8")
        self.assertNotIn("playwright-core install", workflow)
        self.assertIn("$CHROMIUM_VERSION", workflow)
        self.assertIn("playwright-core/browsers.json", workflow)

    def test_extraction_keeps_executable_bits(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            archive = root / "browser.zip"
            with zipfile.ZipFile(archive, "w") as zipped:
                for name, mode in (
                    ("tree/chrome", 0o755),
                    ("tree/notes", 0o644),
                    ("tree/unrecorded", 0o644),
                ):
                    entry = zipfile.ZipInfo(name)
                    entry.external_attr = (stat.S_IFREG | mode) << 16
                    zipped.writestr(entry, name)
                # writestr substitutes a default for zero, so clear it afterwards.
                zipped.getinfo("tree/unrecorded").external_attr = 0
            target = root / "out"
            extract(str(archive), str(target))
            self.assertEqual(
                (target / "tree/chrome").read_text(encoding="utf-8"), "tree/chrome"
            )
            self.assertEqual(
                stat.S_IMODE((target / "tree/chrome").stat().st_mode), 0o755
            )
            self.assertEqual(
                stat.S_IMODE((target / "tree/notes").stat().st_mode), 0o644
            )
            self.assertEqual(
                (target / "tree/unrecorded").read_text(encoding="utf-8"),
                "tree/unrecorded",
            )


if __name__ == "__main__":
    unittest.main()
