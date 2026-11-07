"""The live-test runner selects test harnesses, never the package's own binaries."""

from __future__ import annotations

import os
import stat
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).absolute().parents[1] / "run_blender_live_tests.py"
PACKAGE = "path+file:///w/crates/simforge_blender#0.0.0"

FAKE_CARGO = """#!{python}
import json, sys
if sys.argv[1] == "metadata":
    print(json.dumps({{"packages": [{{"id": {package!r}, "name": "simforge_blender"}}]}}))
else:
    for artifact in {artifacts!r}:
        print(json.dumps(artifact))
"""
# Lists one ignored test and reports one executed pass, as libtest does.
FAKE_HARNESS = """#!{python}
import sys
if "--list" in sys.argv:
    print("live_case: test")
else:
    print("test live_case ... ok")
    print("test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out")
"""
# The package binary is a CLI: it rejects libtest's arguments.
FAKE_BINARY = """#!{python}
import sys
sys.stderr.write("error: unexpected argument '--list' found\\n")
sys.exit(2)
"""


def executable(path: Path, text: str) -> Path:
    path.write_text(text)
    path.chmod(path.stat().st_mode | stat.S_IXUSR)
    return path


def artifact(name: str, kind: str, harness: bool, path: Path) -> dict:
    return {
        "reason": "compiler-artifact",
        "package_id": PACKAGE,
        "target": {"name": name, "kind": [kind], "test": True},
        "profile": {"test": harness},
        "executable": str(path),
    }


class RunnerTests(unittest.TestCase):
    def run_runner(self, artifacts: list[dict], root: Path) -> subprocess.CompletedProcess:
        tools = root / "tools"
        tools.mkdir(exist_ok=True)
        executable(tools / "cargo", FAKE_CARGO.format(python=sys.executable, package=PACKAGE, artifacts=artifacts))
        env = {"PATH": f"{tools}{os.pathsep}{os.environ['PATH']}"}
        return subprocess.run([sys.executable, "-B", str(SCRIPT)], env=env, capture_output=True, text=True, timeout=60)

    def test_runs_ignored_tests_of_harnesses_and_skips_the_package_binary(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            harness = executable(root / "live-harness", FAKE_HARNESS.format(python=sys.executable))
            binary = executable(root / "simforge", FAKE_BINARY.format(python=sys.executable))
            result = self.run_runner(
                [artifact("simforge", "bin", False, binary), artifact("live_blender", "test", True, harness)], root
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertIn("Running live_blender::live_case", result.stdout)
            self.assertIn("Ran 1 ignored Blender runtime test(s).", result.stdout)

    def test_refuses_a_run_that_selects_no_test(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            binary = executable(root / "simforge", FAKE_BINARY.format(python=sys.executable))
            result = self.run_runner([artifact("simforge", "bin", False, binary)], root)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("refusing a vacuous pass", result.stderr)


if __name__ == "__main__":
    unittest.main()
