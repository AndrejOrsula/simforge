import json
from pathlib import Path
from types import MappingProxyType

import pytest

import simforge


def cube_catalog():
    return {
        "schema_version": 1,
        "name": "test_catalog",
        "version": "1",
        "license": "MIT",
        "description": "test catalog",
        "assets": {
            "cube": {
                "kind": "model",
                "description": "A parameterized cube",
                "randomizable": True,
                "tags": ["primitive"],
                "parameters": {
                    "size": {"type": "number", "default": 1.0, "minimum": 0.1}
                },
                "recipe": {
                    "schema_version": 1,
                    "name": "catalog_cube",
                    "kind": "model",
                    "generator": "native",
                    "metadata": {"source": {"$path": "assets/source.obj"}},
                    "objects": [
                        {
                            "name": "cube",
                            "geometry": {
                                "kind": "graph",
                                "graph": {
                                    "schema_version": 1,
                                    "nodes": {
                                        "cube": {
                                            "op": "Cube",
                                            "size": [
                                                {"$param": "size"},
                                                {"$param": "size"},
                                                {"$param": "size"},
                                            ],
                                        }
                                    },
                                    "output": "cube",
                                },
                            },
                        }
                    ],
                },
            }
        },
    }


def test_catalog_load_assets_and_recipe(tmp_path):
    path = tmp_path / "catalog.json"
    path.write_text(json.dumps(cube_catalog()), encoding="utf-8")
    assert simforge.load_catalog(path)["name"] == "test_catalog"
    assert simforge.catalog_assets(path) == [
        {
            "name": "cube",
            "kind": "model",
            "description": "A parameterized cube",
            "randomizable": True,
            "tags": ["primitive"],
            "parameters": {"size": {"type": "number", "default": 1.0, "minimum": 0.1,
                                        "maximum": None, "exclusive_minimum": None,
                                        "exclusive_maximum": None, "values": None,
                                        "description": None}},
        }
    ]
    recipe = simforge.catalog_recipe(path, "cube", {"size": 2.5})
    assert recipe["objects"][0]["geometry"]["graph"]["nodes"]["cube"]["size"] == [2.5] * 3
    # Any mapping is accepted, as the annotation says, not only a dict.
    assert simforge.catalog_recipe(path, "cube", MappingProxyType({"size": 2.5})) == recipe
    assert recipe["metadata"] == {
        "source": str(tmp_path / "assets" / "source.obj"),
        "simforge_catalog": "test_catalog",
        "simforge_catalog_version": "1",
        "simforge_catalog_asset": "cube",
    }


def test_catalog_paths_are_canonical_and_instantiation_validates(tmp_path):
    path = tmp_path / "catalog.json"
    catalog = cube_catalog()
    catalog["assets"]["cube"]["parameters"]["size"]["default"] = 0.0
    path.write_text(json.dumps(catalog), encoding="utf-8")
    with pytest.raises(simforge.InvalidRecipeError):
        simforge.load_catalog(path)

    catalog = cube_catalog()
    path.write_text(json.dumps(catalog), encoding="utf-8")
    with pytest.raises(simforge.InvalidRecipeError, match="below its minimum"):
        simforge.catalog_recipe(path, "cube", {"size": 0.0})
    with pytest.raises(simforge.InvalidRecipeError, match="unknown parameter"):
        simforge.catalog_recipe(path, "cube", {"other": 1})
    with pytest.raises(simforge.InvalidRecipeError, match="mapping"):
        simforge.catalog_recipe(path, "cube", "not a mapping")


def test_catalog_bounded_regular_file_and_parse_errors(tmp_path):
    directory = tmp_path / "directory"
    directory.mkdir()
    with pytest.raises(ValueError, match="regular file"):
        simforge.load_catalog(directory)
    bad = tmp_path / "bad.json"
    bad.write_text("{}", encoding="utf-8")
    with pytest.raises(simforge.InvalidRecipeError):
        simforge.load_catalog(bad)
    large = tmp_path / "large.json"
    large.write_bytes(b" " * (8 * 1024 * 1024 + 1))
    with pytest.raises(ValueError, match="8388608"):
        simforge.load_catalog(large)


FOUNDRY = Path(__file__).resolve().parents[3] / "catalogs" / "foundry" / "catalog.json"


def test_foundry_catalog_lists_legacy_names_and_instantiates_overrides():
    assets = {asset["name"]: asset for asset in simforge.catalog_assets(FOUNDRY)}
    assert len(assets) == 19
    assert assets["module_geo"]["randomizable"] is False
    assert assets["moon_rock"]["kind"] == "model"
    assert assets["rock_geo"]["parameters"]["scale"]["default"] == [0.08, 0.08, 0.04]

    recipe = simforge.catalog_recipe(
        FOUNDRY, "scoop_random", {"mount_radius": 0.03, "normal_resolution": 2048}
    )
    operations = recipe["extensions"]["blender:operations"]
    scoop = operations["objects"]["scoop_random"]["modifiers"][0]
    assert scoop["group"] == "random_scoop"
    assert scoop["inputs"]["mount_radius"]["value"] == 0.03
    maps = {item["map"]: item for item in recipe["extensions"]["blender:bake"]["maps"]}
    assert maps["normal"]["resolution"] == 2048
    assert maps["base_color"]["resolution"] == 1024
    for resource in operations["resources"].values():
        assert Path(resource["path"]).is_file()
    assert recipe["metadata"]["simforge_catalog_asset"] == "scoop_random"

    with pytest.raises(simforge.InvalidRecipeError, match="exclusive minimum"):
        simforge.catalog_recipe(FOUNDRY, "rock_geo", {"scale": [0.0, 0.1, 0.1]})
