"""Checks for helpers of the live Blender CLI smoke that need no Blender runtime."""

from __future__ import annotations

import ast
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from typing import Any

SCRIPT = Path(__file__).absolute().parents[1] / "blender_cli_smoke.py"


def smoke_function(name: str) -> Any:
    """Compile the smoke script's top-level functions without running the script."""
    module = ast.parse(SCRIPT.read_text(encoding="utf-8"), str(SCRIPT))
    functions = [node for node in module.body if isinstance(node, ast.FunctionDef)]
    namespace: dict[str, Any] = {"os": os, "Path": Path}
    exec(compile(ast.Module(functions, []), str(SCRIPT), "exec"), namespace)
    return namespace[name]


@unittest.skipUnless(Path("/proc/self/stat").is_file(), "needs Linux /proc")
class BusyWorkerTests(unittest.TestCase):
    def worker(self, session: Path) -> subprocess.Popen[bytes]:
        """Start a child whose argv looks like a Blender worker's."""
        child = subprocess.Popen(
            [
                sys.executable,
                "-c",
                "import sys; sys.stdin.read()",
                "__worker",
                "--session",
                str(session),
            ],
            stdin=subprocess.PIPE,
        )
        self.addCleanup(child.wait)
        self.addCleanup(child.stdin.close)
        return child

    def test_finds_a_worker_with_a_pending_generate_request(self) -> None:
        busy_worker_of = smoke_function("busy_worker_of")
        with tempfile.TemporaryDirectory() as directory:
            session = Path(directory)
            (session / "request-1.json").write_text('{"action":"generate"}')
            child = self.worker(session)
            self.assertEqual(busy_worker_of(os.getpid()), child.pid)
            # The worker belongs to this process, so another parent has no busy worker.
            self.assertIsNone(busy_worker_of(1))
            (session / "response-1.json").write_text("{}")
            self.assertIsNone(busy_worker_of(os.getpid()))

    def test_skips_a_request_that_vanishes_after_listing(self) -> None:
        busy_worker_of = smoke_function("busy_worker_of")
        with tempfile.TemporaryDirectory() as directory:
            session = Path(directory)
            # A dangling link is listed by glob but cannot be read, as when the worker
            # removes a request between the listing and the read.
            (session / "request-1.json").symlink_to(session / "removed.json")
            self.worker(session)
            self.assertIsNone(busy_worker_of(os.getpid()))


if __name__ == "__main__":
    unittest.main()
