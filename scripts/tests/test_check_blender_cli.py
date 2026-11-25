from __future__ import annotations

import ast
import errno
import os
from pathlib import Path
import shutil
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


class BlenderScriptWarmCacheTests(unittest.TestCase):
    def executable(self, path: Path, source: str) -> None:
        path.write_text(f"#!{sys.executable}\n{source}", encoding="utf-8")
        path.chmod(0o755)

    def run_check(self, has_lock: bool) -> subprocess.CompletedProcess[str]:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            repo = root / "repo"
            scripts = repo / "scripts"
            scripts.mkdir(parents=True)
            script = scripts / "check_blender.sh"
            shutil.copy2(SCRIPTS / "check_blender.sh", script)

            manifest = repo / "crates/simforge_blender/Cargo.toml"
            manifest.parent.mkdir(parents=True)
            manifest.write_text("[package]\nname = \"simforge_blender\"\n", encoding="utf-8")
            lock = manifest.parent / "Cargo.lock"
            if has_lock:
                lock.write_text("version = 4\n", encoding="utf-8")
            (repo / "target/usd-python313/pxr").mkdir(parents=True)

            tools = root / "bin"
            tools.mkdir()
            cargo_home = root / "cargo-home"
            events = root / "events"
            toolchain = root / "toolchain"
            toolchain_cargo = toolchain / "bin/cargo"
            (toolchain / "bin").mkdir(parents=True)
            (toolchain / "lib/rustlib").mkdir(parents=True)
            self.executable(
                tools / "rustup",
                "import os\nprint(os.environ[\"TEST_TOOLCHAIN_CARGO\"])\n",
            )
            self.executable(
                tools / "cargo",
                "import os, pathlib, sys\n"
                "args=sys.argv[1:]\n"
                "assert args[0] == \"fetch\", args\n"
                "manifest=pathlib.Path(args[args.index(\"--manifest-path\")+1])\n"
                "lock=manifest.parent/\"Cargo.lock\"\n"
                "expected=os.environ[\"TEST_HAS_LOCK\"] == \"1\"\n"
                "assert lock.exists() == expected, \"unexpected initial lock state\"\n"
                "assert ((\"--locked\" in args) == expected), args\n"
                "(pathlib.Path(os.environ[\"CARGO_HOME\"])/\"registry/index\").mkdir(parents=True,exist_ok=True)\n"
                "if not expected: lock.write_text(\"version = 4\"+chr(10))\n"
                "pathlib.Path(os.environ[\"TEST_EVENTS\"]).write_text(\"fetch\"+chr(10))\n",
            )
            self.executable(
                tools / "docker",
                "import os, pathlib, sys\n"
                "args=sys.argv[1:]\n"
                "if args[:2] == [\"container\", \"ls\"]: raise SystemExit(0)\n"
                "assert args[0] == \"run\", args\n"
                "assert args[args.index(\"--network\")+1] == \"none\", args\n"
                "lock=pathlib.Path(os.environ[\"TEST_MANIFEST\"]).parent/\"Cargo.lock\"\n"
                "assert lock.is_file(), \"Cargo.lock missing before offline container\"\n"
                "registry=pathlib.Path(os.environ[\"CARGO_HOME\"])/\"registry\"\n"
                "assert registry.is_dir(), \"Cargo registry was not warmed\"\n"
                "mount=pathlib.Path(os.environ[\"CARGO_HOME\"]).as_posix()+\"/registry:/tmp/cargo-home/registry:ro\"\n"
                "assert mount in args, args\n"
                "assert pathlib.Path(os.environ[\"TEST_EVENTS\"]).read_text().splitlines() == [\"fetch\"]\n"
                "path=pathlib.Path(args[args.index(\"--cidfile\")+1])\n"
                "path.write_text(\"test-container-id\"+chr(10))\n"
                "pathlib.Path(os.environ[\"TEST_EVENTS\"]).write_text(\"fetch\"+chr(10)+\"docker-run\"+chr(10))\n",
            )

            environment = os.environ.copy()
            environment.update(
                {
                    "PATH": f"{tools}{os.pathsep}{os.environ['PATH']}",
                    "CARGO_HOME": str(cargo_home),
                    "TEST_HAS_LOCK": "1" if has_lock else "0",
                    "TEST_MANIFEST": str(manifest),
                    "TEST_EVENTS": str(events),
                    "TEST_TOOLCHAIN_CARGO": str(toolchain_cargo),
                }
            )
            return subprocess.run(
                ["bash", str(script)],
                cwd=repo,
                env=environment,
                capture_output=True,
                text=True,
                check=False,
                timeout=60,
            )

    def test_cold_checkout_fetches_before_network_disabled_container(self) -> None:
        result = self.run_check(has_lock=False)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("creating its local lock", result.stdout)

    def test_existing_lock_fetches_locked_before_network_disabled_container(self) -> None:
        result = self.run_check(has_lock=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertNotIn("creating its local lock", result.stdout)


if __name__ == "__main__":
    unittest.main()
