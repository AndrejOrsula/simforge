import json
import os
import sys
import threading

import pytest

import simforge


def cube_recipe():
    return {
        "schema_version": 1,
        "name": "python_cube",
        "kind": "model",
        "generator": "native",
        "objects": [
            {
                "name": "cube",
                "geometry": {
                    "kind": "graph",
                    "graph": {
                        "schema_version": 1,
                        "nodes": {"cube": {"op": "Cube", "size": [1, 1, 1]}},
                        "output": "cube",
                    },
                },
            }
        ],
    }


def test_recipe_json_and_mapping_roundtrip():
    recipe = cube_recipe()
    mapping_result = simforge.validate_recipe(recipe)
    string_result = simforge.validate_recipe(json.dumps(recipe))
    assert mapping_result == string_result
    assert mapping_result["valid"] is True
    assert mapping_result["objects"] == 1
    assert len(mapping_result["recipe_hash"]) == 64


def test_native_batch_outputs_and_verified_cache(tmp_path):
    recipe = cube_recipe()
    first = simforge.generate(
        recipe, tmp_path, formats=["obj"], seed=17, count=2, use_cache=True
    )
    assert len(first) == 2
    assert [record["manifest"]["seed"] for record in first] == [17, 18]
    assert all(not record["cache_hit"] for record in first)
    for record in first:
        output = tmp_path / record["directory"]
        artifact = next(
            artifact
            for artifact in record["manifest"]["artifacts"]
            if artifact["path"].endswith(".obj")
        )
        data = (output / artifact["path"]).read_bytes()
        assert data.count(b"\nv ") == 8
        assert data.count(b"\nf ") == 12
        assert artifact["bytes"] == len(data) > 0

    second = simforge.generate(
        recipe, tmp_path, formats=["obj"], seed=17, count=2, use_cache=True
    )
    assert [record["cache_hit"] for record in second] == [True, True]
    assert [record["manifest"] for record in first] == [record["manifest"] for record in second]


def test_invalid_recipe_maps_to_python_exception():
    recipe = cube_recipe()
    recipe["schema_version"] = 99
    with pytest.raises(simforge.InvalidRecipeError, match="unsupported recipe schema version"):
        simforge.validate_recipe(recipe)


def test_json_input_size_limit_applies_before_parsing(tmp_path):
    oversized_json = " " * (1024 * 1024 + 1)
    oversized_mapping = {"padding": "x" * (1024 * 1024)}

    with pytest.raises(ValueError, match="JSON input exceeds 1048576 byte limit"):
        simforge.validate_recipe(oversized_json)
    with pytest.raises(ValueError, match="JSON input exceeds 1048576 byte limit"):
        simforge.validate_recipe(oversized_mapping)
    with pytest.raises(ValueError, match="JSON input exceeds 1048576 byte limit"):
        simforge.generate(oversized_json, tmp_path)
    with pytest.raises(ValueError, match="JSON input exceeds 1048576 byte limit"):
        simforge.evaluate_graph(oversized_json)


def test_mapping_size_limit_counts_utf8_bytes_like_a_string():
    # 300,000 two-byte characters: 600,000 UTF-8 bytes, but 1,800,000 as \u escapes.
    recipe = cube_recipe()
    recipe["metadata"] = {"note": "\u00e9" * 300_000}
    from_string = simforge.validate_recipe(json.dumps(recipe, ensure_ascii=False))
    assert simforge.validate_recipe(recipe)["recipe_hash"] == from_string["recipe_hash"]


def test_capabilities_and_graph_evaluation():
    descriptors = simforge.capabilities()["generators"]
    assert descriptors[0]["id"] == "native"
    graph = cube_recipe()["objects"][0]["geometry"]["graph"]
    mesh = simforge.evaluate_graph(graph, seed=5)
    assert len(mesh["positions"]) == 8
    assert len(mesh["triangles"]) == 12


def test_evaluate_graph_allows_python_thread_progress():
    graph = {
        "schema_version": 1,
        "nodes": {
            "grid": {
                "op": "Grid",
                "size": [1, 1],
                "subdivisions": [320, 320],
            }
        },
        "output": "grid",
    }
    ready = threading.Event()
    start = threading.Event()
    progressed = threading.Event()

    def heartbeat():
        ready.set()
        start.wait()
        progressed.set()

    worker = threading.Thread(target=heartbeat)
    worker.start()
    previous_interval = sys.getswitchinterval()
    try:
        assert ready.wait(timeout=2)
        sys.setswitchinterval(10.0)
        start.set()
        assert not progressed.is_set()
        mesh = simforge.evaluate_graph(graph, seed=5)

        # Check before any wait/yield can let a GIL-holding implementation pass.
        assert progressed.is_set()
        assert len(mesh["positions"]) == 321 * 321
        assert len(mesh["triangles"]) == 2 * 320 * 320
    finally:
        start.set()
        sys.setswitchinterval(previous_interval)
        worker.join(timeout=2)
        assert not worker.is_alive()


def test_verify_generated_single_and_multifile_outputs_without_mutation(tmp_path):
    single = simforge.generate(cube_recipe(), tmp_path, formats=["stl"])[0]
    directory = tmp_path / single["directory"]
    before = {path: path.read_bytes() for path in directory.rglob("*") if path.is_file()}
    report = simforge.verify_artifacts(directory)
    assert report["schema_version"] == 1
    assert report["manifest"] == single["manifest"]
    assert report["total_bytes"] == sum(
        artifact["bytes"] for artifact in single["manifest"]["artifacts"]
    )
    assert {path: path.read_bytes() for path in before} == before

    multiple = simforge.generate(cube_recipe(), tmp_path, formats=["gltf"])[0]
    multifile_dir = tmp_path / multiple["directory"]
    assert len(multiple["manifest"]["artifacts"]) == 2
    before = {path: path.read_bytes() for path in multifile_dir.rglob("*") if path.is_file()}
    manifest = multifile_dir / "manifest.json"
    report = simforge.verify_artifacts(manifest)
    assert report["manifest"] == multiple["manifest"]
    assert {path: path.read_bytes() for path in before} == before


def test_verify_detects_corruption_missing_files_and_options(tmp_path):
    result = simforge.generate(cube_recipe(), tmp_path, formats=["obj"])[0]
    directory = tmp_path / result["directory"]
    artifact = next(directory / item["path"] for item in result["manifest"]["artifacts"])
    with pytest.raises(simforge.CacheError, match="artifact format is undeclared"):
        simforge.verify_artifacts(directory, formats=["stl"])
    with pytest.raises(simforge.CacheError, match="byte limit"):
        simforge.verify_artifacts(directory, max_bytes=0)
    with pytest.raises(simforge.InvalidRecipeError, match="formats"):
        simforge.verify_artifacts(directory, formats=("obj",))
    with pytest.raises(simforge.UnsupportedError, match="unknown output format"):
        simforge.verify_artifacts(directory, formats=["bogus"])

    artifact.write_bytes(artifact.read_bytes() + b"corrupt")
    with pytest.raises(simforge.CacheError, match="length mismatch|digest mismatch"):
        simforge.verify_artifacts(directory)

    artifact.write_bytes(b"")
    with pytest.raises(simforge.CacheError):
        simforge.verify_artifacts(directory)
    artifact.unlink()
    with pytest.raises(simforge.CacheError):
        simforge.verify_artifacts(directory)
    for value in (-1, 1 << 64, True, 1.5):
        with pytest.raises(simforge.InvalidRecipeError, match="max_bytes"):
            simforge.verify_artifacts(directory, max_bytes=value)


def test_output_format_parser_keeps_exact_names_and_error():
    formats = [
        "obj",
        "stl",
        "ply",
        "glb",
        "gltf",
        "sdf",
        "blend",
        "abc",
        "fbx",
        "usd",
        "usda",
        "usdc",
        "usdz",
    ]
    for output_format in formats:
        with pytest.raises(simforge.CacheError):
            simforge.verify_artifacts("missing-output", formats=[output_format])

    for output_format in ["OBJ", " obj", "obj "]:
        with pytest.raises(
            simforge.UnsupportedError,
            match=f'unknown output format "{output_format}"',
        ):
            simforge.verify_artifacts("missing-output", formats=[output_format])


def test_verify_rejects_nonmanifest_path_and_accepts_pathlike(tmp_path):
    with pytest.raises(simforge.CacheError):
        simforge.verify_artifacts(tmp_path / "missing")
    result = simforge.generate(cube_recipe(), tmp_path, formats=["obj"])[0]
    assert simforge.verify_artifacts(os.fspath(tmp_path / result["directory"]))["total_bytes"] > 0


def test_analysis_matches_generation_and_replays_without_writes(tmp_path):
    recipe = cube_recipe()
    before = set(tmp_path.iterdir())
    analysis = simforge.analyze_recipe(recipe, seed=37)
    assert analysis["schema_version"] == 1
    assert analysis["seed"] == 37
    assert analysis["generator"]["id"] == "native"
    assert analysis["recipe_hash"] == simforge.validate_recipe(recipe)["recipe_hash"]
    assert analysis == simforge.analyze_recipe(json.dumps(recipe), seed=37)
    assert set(tmp_path.iterdir()) == before

    generated = simforge.generate(recipe, tmp_path, formats=["obj"], seed=37)[0]
    assert analysis["metrics"] == generated["manifest"]["metrics"]


def test_analysis_rejects_invalid_inputs_and_preserves_native_backend_errors():
    invalid = cube_recipe()
    invalid["schema_version"] = 99
    with pytest.raises(simforge.InvalidRecipeError):
        simforge.analyze_recipe(invalid)
    backend = cube_recipe()
    backend["generator"] = "blender"
    with pytest.raises(simforge.UnsupportedError):
        simforge.analyze_recipe(backend)
    for seed in (-1, 1 << 64, True, 2.5):
        with pytest.raises(simforge.InvalidRecipeError, match="seed"):
            simforge.analyze_recipe(cube_recipe(), seed=seed)


def test_analysis_allows_python_thread_progress():
    recipe = cube_recipe()
    graph = recipe["objects"][0]["geometry"]["graph"]
    graph["nodes"] = {
        "grid": {
            "op": "Grid",
            "size": [1, 1],
            "subdivisions": [320, 320],
        }
    }
    graph["output"] = "grid"
    ready = threading.Event()
    start = threading.Event()
    progressed = threading.Event()

    def heartbeat():
        ready.set()
        start.wait()
        progressed.set()

    worker = threading.Thread(target=heartbeat)
    worker.start()
    previous_interval = sys.getswitchinterval()
    try:
        assert ready.wait(timeout=2)
        sys.setswitchinterval(10.0)
        start.set()
        assert not progressed.is_set()
        analysis = simforge.analyze_recipe(recipe)
        assert progressed.is_set()
        assert analysis["metrics"]["vertices"] == 321 * 321
        assert analysis["metrics"]["triangles"] == 2 * 320 * 320
    finally:
        start.set()
        sys.setswitchinterval(previous_interval)
        worker.join(timeout=2)
        assert not worker.is_alive()
