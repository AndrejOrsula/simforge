import json
import threading

import pytest

import simforge


def cube_recipe():
    return {
        "schema_version": 1,
        "name": "workflow_cube",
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


def test_mesh_quality_and_recipe_quality_reports():
    mesh = simforge.evaluate_graph(cube_recipe()["objects"][0]["geometry"]["graph"])
    quality = simforge.mesh_quality(mesh)
    assert quality == {
        "schema_version": 1,
        "vertices": 8,
        "triangles": 12,
        "unique_edges": 18,
        "boundary_edges": 0,
        "nonmanifold_edges": 0,
        "inconsistent_winding_edges": 0,
        "connected_components": 1,
        "isolated_vertices": 0,
        "degenerate_triangles": 0,
        "surface_area": 6.0,
        "signed_volume": 1.0,
    }
    analysis = simforge.analyze_recipe_quality(cube_recipe(), seed=9)
    assert analysis["seed"] == 9
    assert analysis["metrics"]["vertices"] == 8
    assert analysis["objects"][0] == {"name": "cube", "quality": quality}


def test_mesh_quality_diagnostics_cover_open_and_degenerate_faces():
    mesh = {
        "positions": [[0, 0, 0], [1, 0, 0], [0, 1, 0], [8, 8, 8]],
        "triangles": [[0, 1, 2], [0, 0, 1]],
    }
    result = simforge.mesh_quality(mesh)
    assert result["boundary_edges"] == 3
    assert result["degenerate_triangles"] == 1
    assert result["connected_components"] == 1
    assert result["isolated_vertices"] == 1
    assert result["signed_volume"] is None
    with pytest.raises(simforge.InvalidRecipeError, match="out of bounds"):
        simforge.mesh_quality({**mesh, "triangles": [[0, 1, 99]]})


def test_batch_order_cache_preflight_and_schema(tmp_path):
    recipe = cube_recipe()
    batch = {
        "schema_version": 1,
        "jobs": [
            {"recipe": recipe, "seed": 13},
            {"recipe": recipe, "seed": 4},
            {"recipe": recipe, "seed": 13},
        ],
    }
    first = simforge.generate_batch(batch, tmp_path, formats=["obj"])
    assert [item["job_index"] for item in first] == [0, 1, 2]
    assert [item["record"]["manifest"]["seed"] for item in first] == [13, 4, 13]
    assert [item["record"]["cache_hit"] for item in first] == [False, False, True]
    second = simforge.generate_batch(json.dumps(batch), tmp_path, formats=["obj"])
    assert [item["record"]["cache_hit"] for item in second] == [True] * 3

    invalid = {**batch, "jobs": [batch["jobs"][0], {"recipe": {**recipe, "generator": "missing"}, "seed": 2}]}
    untouched = tmp_path / "preflight"
    with pytest.raises(simforge.UnsupportedError):
        simforge.generate_batch(invalid, untouched)
    assert not untouched.exists()
    with pytest.raises(simforge.InvalidRecipeError, match="schema version"):
        simforge.generate_batch({**batch, "schema_version": 2}, tmp_path / "bad-schema")


def test_batch_input_bound_and_precancelled_token(tmp_path):
    with pytest.raises(ValueError, match="exceeds 8388608 byte limit"):
        simforge.generate_batch(" " * (8 * 1024 * 1024 + 1), tmp_path)
    token = simforge.CancellationToken()
    assert not token.is_cancelled()
    clone = token.clone()
    clone.cancel()
    assert token.is_cancelled()
    with pytest.raises(simforge.CancelledError):
        simforge.evaluate_graph(
            cube_recipe()["objects"][0]["geometry"]["graph"], cancellation=token
        )
    with pytest.raises(simforge.CancelledError):
        simforge.analyze_recipe(cube_recipe(), cancellation=token)
    with pytest.raises(simforge.CancelledError):
        simforge.analyze_recipe_quality(cube_recipe(), cancellation=token)
    with pytest.raises(simforge.CancelledError):
        simforge.mesh_quality(
            {
                "positions": [[0, 0, 0], [1, 0, 0], [0, 1, 0]],
                "triangles": [[0, 1, 2]],
            },
            cancellation=token,
        )
    generated = simforge.generate(cube_recipe(), tmp_path / "verification")
    with pytest.raises(simforge.CancelledError):
        simforge.verify_artifacts(
            tmp_path / "verification" / generated[0]["directory"],
            cancellation=token,
        )
    with pytest.raises(simforge.CancelledError):
        simforge.generate(cube_recipe(), tmp_path / "cancelled-generation", cancellation=token)
    with pytest.raises(simforge.CancelledError):
        simforge.generate_batch(
            {"schema_version": 1, "jobs": [{"recipe": cube_recipe(), "seed": 0}]},
            tmp_path,
            cancellation=token,
        )


def test_cancellation_token_can_be_cancelled_concurrently_with_api_call():
    """Exercise cross-thread token sharing; scheduling may cancel before native entry."""
    graph = {
        "schema_version": 1,
        "nodes": {
            "grid": {"op": "Grid", "size": [1, 1], "subdivisions": [700, 700]}
        },
        "output": "grid",
    }
    token = simforge.CancellationToken()
    started = threading.Event()

    def cancel_after_start():
        assert started.wait(timeout=2)
        token.cancel()

    worker = threading.Thread(target=cancel_after_start)
    worker.start()
    started.set()
    try:
        try:
            simforge.evaluate_graph(graph, cancellation=token)
        except simforge.CancelledError:
            pass
        assert token.is_cancelled()
    finally:
        worker.join(timeout=2)
        assert not worker.is_alive()
