from __future__ import annotations

import ast
import errno
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
from typing import Any


SCRIPTS = Path(__file__).resolve().parents[1]
SCRIPT = SCRIPTS / "check_blender_cli.py"


def script_function(name: str) -> Any:
    module = ast.parse(SCRIPT.read_text(encoding="utf-8"), str(SCRIPT))
    functions = [node for node in module.body if isinstance(node, ast.FunctionDef)]
    namespace: dict[str, Any] = {"os": os, "Path": Path}
    exec(compile(ast.Module(functions, []), str(SCRIPT), "exec"), namespace)
    return namespace[name]


@unittest.skipUnless(Path("/proc/self/stat").is_file(), "needs Linux /proc")
class BusyWorkerTests(unittest.TestCase):
    def worker(self, session: Path) -> subprocess.Popen[bytes]:
        child = subprocess.Popen(
            [sys.executable, "-c", "import sys; sys.stdin.read()", "__worker", "--session", str(session)],
            stdin=subprocess.PIPE,
        )
        self.addCleanup(child.wait)
        self.addCleanup(child.stdin.close)
        return child

    def test_finds_a_worker_with_a_pending_generate_request(self) -> None:
        busy_worker_of = script_function("busy_worker_of")
        with tempfile.TemporaryDirectory() as directory:
            session = Path(directory)
            (session / "request-1.json").write_text('{"action":"generate"}')
            child = self.worker(session)
            self.assertEqual(busy_worker_of(os.getpid()), child.pid)
            self.assertIsNone(busy_worker_of(1))
            (session / "response-1.json").write_text("{}")
            self.assertIsNone(busy_worker_of(os.getpid()))

    def test_skips_a_request_that_vanishes_after_listing(self) -> None:
        busy_worker_of = script_function("busy_worker_of")
        with tempfile.TemporaryDirectory() as directory:
            session = Path(directory)
            (session / "request-1.json").symlink_to(session / "removed.json")
            self.worker(session)
            self.assertIsNone(busy_worker_of(os.getpid()))

    def test_process_state_treats_esrch_as_exited(self) -> None:
        process_state = script_function("process_state")
        with patch.object(
            Path,
            "read_text",
            side_effect=ProcessLookupError(errno.ESRCH, "No such process"),
        ):
            self.assertIsNone(process_state(12345))

    def test_process_state_propagates_unexpected_proc_errors(self) -> None:
        process_state = script_function("process_state")
        with patch.object(
            Path,
            "read_text",
            side_effect=PermissionError(errno.EACCES, "Permission denied"),
        ):
            with self.assertRaises(PermissionError):
                process_state(12345)


class BlenderCliEntrypointTests(unittest.TestCase):
    def test_task_output_directory_has_descriptive_name(self) -> None:
        implementation = (SCRIPTS / "check_blender_cli.py").read_text(encoding="utf-8")
        self.assertIn('f"cli-check-{time.time_ns()}"', implementation)

    def test_launcher_reports_a_missing_cli_before_running(self) -> None:
        with tempfile.TemporaryDirectory() as live_output:
            environment = os.environ.copy()
            environment["SIMFORGE_LIVE_OUTPUT"] = live_output
            environment["SIMFORGE_CLI"] = str(Path(live_output) / "missing-simforge")
            result = subprocess.run(
                [sys.executable, str(SCRIPTS / "check_blender_cli.py")],
                cwd=live_output,
                env=environment,
                capture_output=True,
                text=True,
                check=False,
            )
        self.assertEqual(result.returncode, 1)


if __name__ == "__main__":
    unittest.main()
