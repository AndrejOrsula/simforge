import errno
import json
import os
import subprocess
import sys
import time
import types

import pytest
import simforge

from simforge.blender import (
    SimforgeCliError,
    find_executable,
    generate,
    generate_catalog_asset,
    without_bake,
)


def fake_cli(path, *, status=0, stdout='[]', stderr=''):
    script = f"""#!{sys.executable}
import json, os, sys
args = sys.argv[1:]
if os.environ.get('SIMFORGE_TEST_LOG'):
    with open(os.environ['SIMFORGE_TEST_LOG'], 'w', encoding='utf-8') as stream:
        json.dump(args, stream)
if os.environ.get('SIMFORGE_TEST_HANG'):
    import subprocess, time
    worker = subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(60)'])
    with open(os.environ['SIMFORGE_TEST_HANG'], 'w', encoding='utf-8') as stream:
        stream.write(str(worker.pid))
    time.sleep(60)
if os.environ.get('SIMFORGE_TEST_RECIPE'):
    with open(os.environ['SIMFORGE_TEST_RECIPE'], 'w', encoding='utf-8') as stream:
        stream.write(args[1])
sys.stdout.write({stdout!r})
sys.stderr.write({stderr!r})
sys.exit({status})
"""
    path.write_text(script, encoding="utf-8")
    path.chmod(0o755)
    return path


def test_find_executable_precedence(tmp_path, monkeypatch):
    explicit = tmp_path / "explicit"
    explicit.touch()
    monkeypatch.setenv("SIMFORGE_EXECUTABLE", "environment-cli")
    assert find_executable(explicit) == str(explicit)
    assert find_executable() == "environment-cli"


def test_generate_mapping_argv_and_private_recipe_cleanup(tmp_path, monkeypatch):
    cli = fake_cli(tmp_path / "simforge", stdout='[{"ok":true}]')
    log = tmp_path / "argv.json"
    recipe_path_record = tmp_path / "recipe-path.txt"
    monkeypatch.setenv("SIMFORGE_TEST_LOG", str(log))
    monkeypatch.setenv("SIMFORGE_TEST_RECIPE", str(recipe_path_record))
    result = generate(
        {"name": "test"},
        tmp_path / "out",
        seed=9,
        count=2,
        formats=["obj", "glb"],
        cache=False,
        executable=cli,
        timeout=3,
    )
    args = json.loads(log.read_text(encoding="utf-8"))
    assert args[0] == "generate"
    assert args[2:8] == ["--out", str(tmp_path / "out"), "--seed", "9", "--count", "2"]
    assert args[8:] == ["--format", "obj", "--format", "glb", "--no-cache"]
    assert result == [{"ok": True}]
    assert not os.path.exists(recipe_path_record.read_text(encoding="utf-8"))


def test_generate_path_does_not_allocate_private_recipe_directory(tmp_path, monkeypatch):
    cli = fake_cli(tmp_path / "simforge", stdout='[{"ok":true}]')
    recipe_path = tmp_path / "recipe.json"
    recipe_contents = '{"name":"caller-owned"}'
    recipe_path.write_text(recipe_contents, encoding="utf-8")
    log = tmp_path / "argv.json"
    monkeypatch.setenv("SIMFORGE_TEST_LOG", str(log))

    def unavailable_temp_directory(*args, **kwargs):
        raise AssertionError("path inputs must not allocate a private recipe directory")

    monkeypatch.setattr(simforge.blender.tempfile, "TemporaryDirectory", unavailable_temp_directory)
    assert generate(recipe_path, tmp_path / "out", executable=cli) == [{"ok": True}]
    args = json.loads(log.read_text(encoding="utf-8"))
    assert args[1] == str(recipe_path)
    assert recipe_path.read_text(encoding="utf-8") == recipe_contents


def test_generate_cli_error_and_json_error(tmp_path, monkeypatch):
    cli = fake_cli(tmp_path / "simforge-fail", status=7, stderr="bad recipe")
    recipes = []
    original_run = simforge.blender._run

    def capture_recipe(argv, timeout):
        with open(argv[2], encoding="utf-8") as stream:
            recipes.append((argv[2], stream.read()))
        return original_run(argv, timeout)

    monkeypatch.setattr(simforge.blender, "_run", capture_recipe)
    with pytest.raises(SimforgeCliError) as error:
        generate({}, tmp_path / "out", executable=cli)
    assert error.value.returncode == 7
    assert error.value.stderr == "bad recipe"
    assert error.value.argv[1] == "generate"
    assert recipes[0][1] == "{}"
    assert not os.path.exists(recipes[0][0])

    bad_json = fake_cli(tmp_path / "simforge-json", stdout="no json")
    with pytest.raises(json.JSONDecodeError):
        generate({}, tmp_path / "out", executable=bad_json)
    assert recipes[1][1] == "{}"
    assert not os.path.exists(recipes[1][0])


def test_generate_catalog_asset_uses_native_recipe_function(tmp_path, monkeypatch):
    cli = fake_cli(tmp_path / "simforge")
    calls = []

    def catalog_recipe(path, asset, params):
        calls.append((path, asset, params))
        return {"name": "from_catalog"}

    monkeypatch.setattr(simforge, "catalog_recipe", catalog_recipe)
    result = generate_catalog_asset(
        tmp_path / "catalog.json",
        "cube",
        {"size": 2},
        tmp_path / "out",
        executable=cli,
    )
    assert result == []
    assert calls == [(tmp_path / "catalog.json", "cube", {"size": 2})]


def test_generate_forwards_artifact_bound_and_caps_recipe_json(tmp_path, monkeypatch):
    cli = fake_cli(tmp_path / "simforge")
    log = tmp_path / "argv.json"
    monkeypatch.setenv("SIMFORGE_TEST_LOG", str(log))
    generate({"name": "big"}, tmp_path / "out", max_artifact_bytes=8 << 30, executable=cli)
    args = json.loads(log.read_text(encoding="utf-8"))
    assert args[-2:] == ["--max-artifact-bytes", str(8 << 30)]

    log.unlink()
    # Multibyte text counts by its UTF-8 length, like the CLI's byte cap.
    oversized = {"name": "é" * (simforge.blender.RECIPE_JSON_LIMIT // 2)}
    with pytest.raises(ValueError, match="1048576-byte limit"):
        generate(oversized, tmp_path / "out", executable=cli)
    assert not log.exists()
    within = {"name": "é" * (simforge.blender.RECIPE_JSON_LIMIT // 2 - 16)}
    generate(within, tmp_path / "out", executable=cli)
    assert log.exists()
    empty_recipe_bytes = len(json.dumps({"name": ""}, ensure_ascii=False).encode("utf-8"))
    exact = {"name": "é" * ((simforge.blender.RECIPE_JSON_LIMIT - empty_recipe_bytes) // 2)}
    assert len(json.dumps(exact, ensure_ascii=False).encode("utf-8")) == simforge.blender.RECIPE_JSON_LIMIT
    generate(exact, tmp_path / "out", executable=cli)
    assert log.exists()


def test_generate_forwards_worker_timeout(tmp_path, monkeypatch):
    cli = fake_cli(tmp_path / "simforge")
    log = tmp_path / "argv.json"
    monkeypatch.setenv("SIMFORGE_TEST_LOG", str(log))
    generate({"name": "baked"}, tmp_path / "out", executable=cli)
    assert "--worker-timeout" not in json.loads(log.read_text(encoding="utf-8"))
    monkeypatch.setattr(simforge, "catalog_recipe", lambda path, asset, params: {"name": "baked"})
    generate_catalog_asset(tmp_path / "catalog.json", "rock", out=tmp_path / "out", worker_timeout=7200, executable=cli)
    assert json.loads(log.read_text(encoding="utf-8"))[-2:] == ["--worker-timeout", "7200"]


def test_generate_serializes_any_mapping(tmp_path, monkeypatch):
    cli = fake_cli(tmp_path / "simforge")
    recipes = []
    original_run = simforge.blender._run

    def capture(argv, timeout):
        recipes.append(json.loads(open(argv[2], encoding="utf-8").read()))
        return original_run(argv, timeout)

    monkeypatch.setattr(simforge.blender, "_run", capture)
    recipe = types.MappingProxyType(
        {"name": "proxy", "metadata": types.MappingProxyType({"source": "test"})}
    )
    assert generate(recipe, tmp_path / "out", executable=cli) == []
    assert recipes == [{"name": "proxy", "metadata": {"source": "test"}}]


@pytest.mark.parametrize("value", [float("nan"), float("inf"), float("-inf")])
def test_generate_rejects_nonfinite_numbers_before_starting_the_cli(tmp_path, monkeypatch, value):
    cli = fake_cli(tmp_path / "simforge")
    log = tmp_path / "argv.json"
    monkeypatch.setenv("SIMFORGE_TEST_LOG", str(log))
    with pytest.raises(ValueError, match="JSON compliant"):
        generate({"name": "nonfinite", "metadata": {"value": value}}, tmp_path / "out", executable=cli)
    assert not log.exists()


@pytest.mark.parametrize(
    "kwargs",
    [
        {"seed": -1},
        {"seed": True},
        {"count": 0},
        {"count": 1.5},
        {"max_artifact_bytes": -1},
        {"worker_timeout": 0},
        {"worker_timeout": 1.5},
    ],
)
def test_generate_rejects_invalid_seed_and_count(tmp_path, kwargs):
    with pytest.raises(ValueError):
        generate({}, tmp_path / "out", executable="missing-cli", **kwargs)


def _process_gone(pid):
    try:
        with open(f"/proc/{pid}/stat", encoding="utf-8") as process_stat:
            state = process_stat.read().rsplit(")", 1)[1].split()[0]
    except (FileNotFoundError, ProcessLookupError):
        return True
    return state == "Z"


def test_process_gone_treats_esrch_as_exited(monkeypatch):
    def missing_process(path, **kwargs):
        raise ProcessLookupError(errno.ESRCH, "No such process", path)

    monkeypatch.setattr("builtins.open", missing_process)
    assert _process_gone(12345)


def test_process_gone_propagates_unexpected_proc_errors(monkeypatch):
    def unreadable_process(path, **kwargs):
        raise PermissionError(errno.EACCES, "Permission denied", path)

    monkeypatch.setattr("builtins.open", unreadable_process)
    with pytest.raises(PermissionError):
        _process_gone(12345)


@pytest.mark.skipif(not os.path.isdir("/proc/self"), reason="needs Linux /proc")
def test_generate_timeout_stops_worker_grandchild(tmp_path, monkeypatch):
    cli = fake_cli(tmp_path / "simforge-hang")
    pid_file = tmp_path / "worker.pid"
    monkeypatch.setenv("SIMFORGE_TEST_HANG", str(pid_file))
    started = time.monotonic()
    with pytest.raises(subprocess.TimeoutExpired):
        generate({}, tmp_path / "out", executable=cli, timeout=2)
    assert time.monotonic() - started < 30
    worker = int(pid_file.read_text(encoding="utf-8"))
    deadline = time.monotonic() + 10
    while not _process_gone(worker) and time.monotonic() < deadline:
        time.sleep(0.05)
    assert _process_gone(worker)


def test_without_bake_copies_and_drops_only_the_bake_extension():
    recipe = {
        "name": "baked",
        "extensions": {"blender:bake": {"schema_version": 2}, "blender:operations": {"x": 1}},
    }
    stripped = without_bake(recipe)
    assert stripped == {"name": "baked", "extensions": {"blender:operations": {"x": 1}}}
    assert "blender:bake" in recipe["extensions"]
    assert without_bake({"name": "plain"}) == {"name": "plain"}


def test_generate_catalog_asset_can_skip_baking(tmp_path, monkeypatch):
    cli = fake_cli(tmp_path / "simforge")
    recipes = []

    def catalog_recipe(path, asset, params):
        return {"name": "baked", "extensions": {"blender:bake": {"schema_version": 2}}}

    original_run = simforge.blender._run

    def capture(argv, timeout):
        recipes.append(json.loads(open(argv[2], encoding="utf-8").read()))
        return original_run(argv, timeout)

    monkeypatch.setattr(simforge, "catalog_recipe", catalog_recipe)
    monkeypatch.setattr(simforge.blender, "_run", capture)
    generate_catalog_asset(tmp_path / "catalog.json", "rock", out=tmp_path / "out", bake=False, executable=cli)
    generate_catalog_asset(tmp_path / "catalog.json", "rock", out=tmp_path / "out", executable=cli)
    assert recipes == [
        {"name": "baked", "extensions": {}},
        {"name": "baked", "extensions": {"blender:bake": {"schema_version": 2}}},
    ]
