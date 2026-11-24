import os
import io
import sys
import subprocess
import tempfile
import types
import unittest
import sysconfig
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from unittest.mock import patch

from scripts import build_python_package as builder


class BuildPythonPackageTests(unittest.TestCase):
    def run_build(self, outdir, checker, extra_env=None, no_isolation=True, archives=None,
                  sysroot_output=None, build_returncode=0, main_args=None,
                  tmp_unusable=False):
        with tempfile.TemporaryDirectory(prefix="home with space ") as root:
            home = Path(root) / "user home"
            home.mkdir()
            home_link = Path(root) / "home link"
            home_link.symlink_to(home, target_is_directory=True)
            cargo = Path(root) / "cargo home"
            rustup = Path(root) / "rustup home"
            sysroot = Path(root) / "rust toolchain" / "lib" / "rustlib"
            target = Path(root) / "reused target"
            private_tmp = Path(root) / "private temp"
            private_tmp.mkdir()
            env = {
                **os.environ,
                "HOME": str(home_link),
                "CARGO_HOME": str(cargo),
                "RUSTUP_HOME": str(rustup),
                "CARGO_TARGET_DIR": str(target),
                "TMPDIR": str(private_tmp),
                "RUSTC": str(Path(root) / "rust compiler"),
                "RUSTFLAGS": "-D warnings",
            }
            for key, value in (extra_env or {}).items():
                if value is None:
                    env.pop(key, None)
                else:
                    env[key] = value
            calls = []

            def fake_run(command, **kwargs):
                calls.append((command, kwargs))
                if command[-2:] == ["--print", "sysroot"]:
                    return types.SimpleNamespace(
                        stdout=f"{sysroot}\n" if sysroot_output is None else sysroot_output
                    )
                dist = Path(command[command.index("--outdir") + 1])
                for name, contents in (archives or {
                    "simforge-test.whl": b"wheel", "simforge-test.tar.gz": b"sdist"
                }).items():
                    (dist / name).write_bytes(contents)
                if build_returncode and kwargs.get("check"):
                    raise subprocess.CalledProcessError(build_returncode, command)
                return types.SimpleNamespace(stdout="", returncode=build_returncode)

            stdout = io.StringIO()
            stderr = io.StringIO()
            is_dir = Path.is_dir

            def patched_is_dir(path):
                return False if tmp_unusable and path == Path("/tmp") else is_dir(path)

            with (
                patch.dict(os.environ, env, clear=True),
                patch.object(builder.subprocess, "run", new=fake_run),
                patch.object(builder, "check_package", new=checker),
                patch.object(tempfile, "tempdir", None),
                patch.object(Path, "is_dir", new=patched_is_dir),
                redirect_stdout(stdout),
                redirect_stderr(stderr),
            ):
                if main_args is None:
                    builder.build(Path(__file__).resolve().parents[2], outdir, no_isolation)
                    status = None
                else:
                    with patch.object(sys, "argv", ["build_python_package.py", *main_args]):
                        status = builder.main()
            return calls, stdout.getvalue(), stderr.getvalue(), status

    def test_builds_once_from_project_and_publishes_only_checked_archives(self):
        with tempfile.TemporaryDirectory() as output:
            outdir = Path(output)
            (outdir / "keep.txt").write_text("keep")
            sentinel = outdir / "sentinel.txt"
            sentinel.write_text("outside link target")
            (outdir / "simforge-test.whl").symlink_to(sentinel)
            checked = []
            calls, output, _, _ = self.run_build(outdir, lambda *args, **kwargs: checked.append((args, kwargs)))
            self.assertEqual(len(calls), 2)  # rustc sysroot query and one build invocation
            self.assertEqual(len(calls[0][0]), 3)
            self.assertIn("rust compiler", calls[0][0][0])
            self.assertEqual(calls[0][0][1:], ["--print", "sysroot"])
            self.assertEqual(calls[0][1]["cwd"], Path(__file__).resolve().parents[2])
            command, options = calls[-1]
            self.assertEqual(command[1:3], ["-m", "build"])
            self.assertIn("--no-isolation", command)
            self.assertEqual(command[-1], str(Path(__file__).resolve().parents[2]))
            scratch = Path(options["env"]["TMPDIR"]).resolve()
            if os.name == "posix" and Path("/tmp").is_dir():
                self.assertEqual(scratch.parent, Path("/tmp").resolve())
            self.assertTrue(scratch.name.startswith("simforge-python-build-"))
            flags = options["env"]["CARGO_ENCODED_RUSTFLAGS"].split("\x1f")
            self.assertIn("-D", flags)
            self.assertIn("warnings", flags)
            self.assertTrue(any("user home" in flag for flag in flags))
            self.assertIn("--locked --compatibility pypi", options["env"]["MATURIN_PEP517_ARGS"])
            self.assertEqual(checked[0][1]["forbidden_paths"], sorted(checked[0][1]["forbidden_paths"]))
            self.assertNotIn(str(scratch), checked[0][1]["forbidden_paths"])
            self.assertEqual((outdir / "keep.txt").read_text(), "keep")
            self.assertEqual(sentinel.read_text(), "outside link target")
            self.assertFalse((outdir / "simforge-test.whl").is_symlink())
            self.assertEqual((outdir / "simforge-test.whl").read_bytes(), b"wheel")
            self.assertEqual((outdir / "simforge-test.tar.gz").read_bytes(), b"sdist")
            self.assertIn(str(outdir / "simforge-test.tar.gz"), output)
            self.assertIn(str(outdir / "simforge-test.whl"), output)

    def test_default_isolation_and_missing_target_directory(self):
        with tempfile.TemporaryDirectory() as output:
            calls, _, _, _ = self.run_build(
                Path(output), lambda *args, **kwargs: None,
                {"CARGO_TARGET_DIR": None}, no_isolation=False,
            )
            command, env = calls[-1]
            self.assertNotIn("--no-isolation", command)
            self.assertEqual(env["env"]["PATH"], os.environ["PATH"])
            self.assertNotIn("CARGO_TARGET_DIR", env["env"])
            self.assertFalse(any(flag.endswith("=../target") for flag in env["env"]["CARGO_ENCODED_RUSTFLAGS"].split("\x1f")))

    def test_unusable_tmp_uses_the_configured_fallback(self):
        with tempfile.TemporaryDirectory() as output:
            calls, _, _, _ = self.run_build(
                Path(output), lambda *args, **kwargs: None,
                tmp_unusable=True,
            )
            scratch = Path(calls[-1][1]["env"]["TMPDIR"]).resolve()
            configured_temp = Path(calls[0][0][0]).parent / "private temp"
            self.assertEqual(scratch.parent, configured_temp.resolve())

    def test_relative_target_and_nonisolated_path_precedence(self):
        with tempfile.TemporaryDirectory() as output:
            calls, _, _, _ = self.run_build(
                Path(output), lambda *args, **kwargs: None,
                {"CARGO_TARGET_DIR": "relative target"},
            )
            command, options = calls[-1]
            path_parts = options["env"]["PATH"].split(os.pathsep)
            self.assertEqual(path_parts[0], sysconfig.get_path("scripts"))
            self.assertEqual(path_parts[1:], os.environ["PATH"].split(os.pathsep))
            self.assertEqual(command[3], "--no-isolation")
            self.assertEqual(Path(options["env"]["CARGO_TARGET_DIR"]), calls[0][1]["cwd"] / "relative target")
            self.assertTrue(any(flag.endswith("=../target") for flag in options["env"]["CARGO_ENCODED_RUSTFLAGS"].split("\x1f")))

    def test_encoded_flags_win_and_root_home_is_not_a_forbidden_path(self):
        with tempfile.TemporaryDirectory() as output:
            checked = []
            calls, _, _, _ = self.run_build(
                Path(output),
                lambda *args, **kwargs: checked.append(kwargs["forbidden_paths"]),
                {"HOME": "/", "CARGO_ENCODED_RUSTFLAGS": "-C\x1fopt-level=2"},
            )
            self.assertNotIn("/", checked[0])
            flags = calls[-1][1]["env"]["CARGO_ENCODED_RUSTFLAGS"].split("\x1f")
            self.assertIn("-C", flags)
            self.assertIn("opt-level=2", flags)
            self.assertNotIn("-D", flags)

    def test_empty_encoded_flags_suppress_plain_flags_without_empty_argument(self):
        with tempfile.TemporaryDirectory() as output:
            calls, _, _, _ = self.run_build(
                Path(output), lambda *args, **kwargs: None,
                {"CARGO_ENCODED_RUSTFLAGS": ""},
            )
            flags = calls[-1][1]["env"]["CARGO_ENCODED_RUSTFLAGS"].split("\x1f")
            self.assertNotIn("", flags)
            self.assertNotIn("-D", flags)

    def test_empty_rustc_sysroot_fails_before_build_and_publication(self):
        with tempfile.TemporaryDirectory() as output:
            outdir = Path(output)
            (outdir / "keep.txt").write_text("keep")
            with self.assertRaisesRegex(RuntimeError, "empty sysroot"):
                self.run_build(outdir, lambda *args, **kwargs: None, sysroot_output="")
            self.assertEqual([path.name for path in outdir.iterdir()], ["keep.txt"])

    def test_failed_build_command_is_not_treated_as_success(self):
        with tempfile.TemporaryDirectory() as output:
            outdir = Path(output) / "nested" / "dist"
            with self.assertRaises(subprocess.CalledProcessError):
                self.run_build(outdir, lambda *args, **kwargs: None, build_returncode=7)
            self.assertEqual(list(outdir.iterdir()), [])

    def test_verification_failure_keeps_existing_files_and_publishes_nothing(self):
        with tempfile.TemporaryDirectory() as output:
            outdir = Path(output)
            (outdir / "keep.txt").write_text("keep")
            (outdir / "simforge-test.whl").write_bytes(b"old wheel")
            sentinel = outdir / "sentinel.txt"
            sentinel.write_text("target")
            (outdir / "simforge-test.tar.gz").symlink_to(sentinel)

            def reject(*args, **kwargs):
                raise builder.PackageCheckError("rejected")

            with self.assertRaisesRegex(builder.PackageCheckError, "rejected"):
                self.run_build(outdir, reject)
            self.assertEqual((outdir / "simforge-test.whl").read_bytes(), b"old wheel")
            self.assertTrue((outdir / "simforge-test.tar.gz").is_symlink())
            self.assertEqual(sentinel.read_text(), "target")
            self.assertEqual(sorted(path.name for path in outdir.iterdir()), [
                "keep.txt", "sentinel.txt", "simforge-test.tar.gz", "simforge-test.whl"
            ])

    def test_missing_or_extra_archives_never_publish(self):
        for archive_set in (
            {"simforge-test.whl": b"wheel"},
            {"simforge-test.whl": b"wheel", "simforge-test.tar.gz": b"sdist", "extra.whl": b"extra"},
        ):
            with self.subTest(archive_names=sorted(archive_set)), tempfile.TemporaryDirectory() as output:
                outdir = Path(output)
                (outdir / "keep.txt").write_text("keep")
                with self.assertRaisesRegex(RuntimeError, "expected one wheel and sdist"):
                    self.run_build(outdir, lambda *args, **kwargs: None, archives=archive_set)
                self.assertEqual([path.name for path in outdir.iterdir()], ["keep.txt"])

    def test_main_default_isolation_success_and_archive_failure(self):
        for archive_set, expected_status in (
            ({"simforge-test.whl": b"wheel", "simforge-test.tar.gz": b"sdist"}, 0),
            ({"simforge-test.whl": b"wheel"}, 1),
        ):
            with self.subTest(expected_status=expected_status), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                outdir = root / "nested" / "published"
                calls, stdout, stderr, status = self.run_build(
                    outdir,
                    lambda *args, **kwargs: None,
                    {"RUSTC": "rustc with spaces", "HOME": str(root)},
                    no_isolation=False,
                    archives=archive_set,
                    main_args=["--outdir", str(outdir)],
                )
                self.assertEqual(status, expected_status)
                self.assertNotIn("--no-isolation", calls[-1][0])
                self.assertEqual(calls[-1][0][-1], str(Path(__file__).resolve().parents[2]))
                if expected_status == 0:
                    self.assertIn(str(outdir / "simforge-test.whl"), stdout)
                    self.assertTrue((outdir / "simforge-test.whl").is_file())
                    self.assertTrue((outdir / "simforge-test.tar.gz").is_file())
                else:
                    self.assertIn("expected one wheel and sdist", stderr)
                    self.assertEqual(list(outdir.iterdir()), [])


if __name__ == "__main__":
    unittest.main()
