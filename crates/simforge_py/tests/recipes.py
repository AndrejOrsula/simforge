"""Recipes shared by the native binding tests."""


def cube_recipe():
    return {
        "schema_version": 1,
        "name": "cube",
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
