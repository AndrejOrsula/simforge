import json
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
