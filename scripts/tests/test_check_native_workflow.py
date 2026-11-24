from __future__ import annotations

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]


class NativeWorkflowEntrypointTests(unittest.TestCase):
    def test_launcher_shows_usage_outside_the_checkout(self) -> None:
        with tempfile.TemporaryDirectory() as outside_checkout:
            result = subprocess.run(
                [sys.executable, str(ROOT / "scripts" / "check_native_workflow.py"), "--help"],
                cwd=outside_checkout,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertIn("cli", result.stdout)
            self.assertIn("output_dir", result.stdout)


if __name__ == "__main__":
    unittest.main()
