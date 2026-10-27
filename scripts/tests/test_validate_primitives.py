"""Source contract checks for the analytic primitive export oracle."""
from __future__ import annotations

import json
import math
import tempfile
import unittest
from pathlib import Path

import numpy as np
import trimesh

from scripts.validate_primitives import (
    SHAPES, ValidationError, gltf_materials, obj_materials, polygon_metrics, validate_coverage, validate_file,
)

ROOT = Path(__file__).resolve().parents[2]

class PrimitiveFixtureTests(unittest.TestCase):
    def test_recipe_has_separated_colored_analytic_primitives(self) -> None:
        recipe = json.loads((ROOT / "crates/simforge/examples/primitives.json").read_text())
        self.assertEqual(recipe["schema_version"], 1)
        self.assertEqual([item["name"] for item in recipe["objects"]], ["offset_cylinder", "offset_cone"])
        self.assertEqual(set(recipe["materials"]), {"copper", "teal"})
        self.assertEqual([item["material"] for item in recipe["objects"]], ["copper", "teal"])
        nodes = [item["geometry"]["graph"]["nodes"] for item in recipe["objects"]]
        cylinder, cone = nodes[0]["cylinder"], nodes[1]["cone"]
        self.assertEqual(cylinder, {"op": "Cylinder", "radius": 1.25, "depth": 3.5, "segments": 12})
        self.assertEqual(cone, {"op": "Cone", "radius": 0.8, "depth": 2.4, "segments": 8})
        self.assertEqual(recipe["objects"][0]["transform"]["translation"], [-3.0, 0.0, 1.0])
        self.assertEqual(recipe["objects"][1]["transform"]["translation"], [3.0, 0.0, -0.5])

    def test_batch_has_repeated_recipe_with_explicit_nonconsecutive_seeds(self) -> None:
        batch = json.loads((ROOT / "crates/simforge/examples/batch.json").read_text())
        self.assertEqual(batch["schema_version"], 1)
        self.assertEqual([job["seed"] for job in batch["jobs"]], [3, 11, 3])
        self.assertTrue(all(job["recipe"] == batch["jobs"][0]["recipe"] for job in batch["jobs"]))
        self.assertLessEqual(len((ROOT / "crates/simforge/examples/batch.json").read_bytes()), 8192)


    def test_gltf_materials_are_bound_to_the_correct_primitive(self) -> None:
        materials = [{"pbrMetallicRoughness": {"baseColorFactor": shape["color"]}} for shape in SHAPES]
        doc = {"nodes": [{"name": shape["name"], "mesh": index} for index, shape in enumerate(SHAPES)],
               "meshes": [{"primitives": [{"material": index}]} for index in range(2)], "materials": materials}
        gltf_materials(doc)
        doc["meshes"][0]["primitives"][0]["material"] = 1
        doc["meshes"][1]["primitives"][0]["material"] = 0
        with self.assertRaises(ValidationError):
            gltf_materials(doc)

    def test_obj_materials_are_bound_to_the_correct_primitive(self) -> None:
        obj = Path("primitives.obj")
        text = "o offset_cylinder\nusemtl material_0\no offset_cone\nusemtl material_1\n"
        mtl = "newmtl material_0\nKd 0.78 0.32 0.12\nnewmtl material_1\nKd 0.08 0.62 0.58\n"
        obj.write_text(text)
        try:
            obj_materials(obj, mtl)
            swapped = "newmtl material_0\nKd 0.08 0.62 0.58\nnewmtl material_1\nKd 0.78 0.32 0.12\n"
            with self.assertRaises(ValidationError):
                obj_materials(obj, swapped)
        finally:
            obj.unlink()

    def test_coverage_requires_every_native_format_and_unique_sidecars(self) -> None:
        complete = {
            "obj": [Path("primitives.obj"), Path("primitives.mtl")],
            "ply": [Path("primitives.ply")], "stl": [Path("primitives.stl")],
            "gltf": [Path("primitives.gltf"), Path("primitives.bin")],
            "glb": [Path("primitives.glb")],
            "sdf": [Path("model.sdf"), Path("model.config"), Path("meshes/model.glb")],
        }
        validate_coverage(complete)
        missing = dict(complete)
        missing["stl"] = []
        with self.assertRaises(ValidationError):
            validate_coverage(missing)
        duplicate = dict(complete)
        duplicate["glb"] = [Path("primitives.glb"), Path("copy.glb")]
        with self.assertRaises(ValidationError):
            validate_coverage(duplicate)

    def test_polygonal_area_and_volume_are_exact_for_regular_prism_and_pyramid(self) -> None:
        cylinder = {"kind": "cylinder", "radius": 1.0, "depth": 2.0, "segments": 4}
        cone = {"kind": "cone", "radius": 1.0, "depth": 2.0, "segments": 4}
        volume_cylinder, area_cylinder = polygon_metrics(cylinder)
        volume_cone, area_cone = polygon_metrics(cone)
        self.assertTrue(math.isclose(volume_cylinder, 4.0, abs_tol=1e-12))
        self.assertTrue(math.isclose(area_cylinder, 4.0 + 8.0 * math.sqrt(2.0), abs_tol=1e-12))
        self.assertTrue(math.isclose(volume_cone, 4.0 / 3.0, abs_tol=1e-12))
        self.assertTrue(math.isclose(area_cone, 8.0, abs_tol=1e-12))

    def test_a_missing_triangle_is_not_repaired_before_the_watertight_check(self) -> None:
        primitives = []
        for shape in SHAPES:
            make = trimesh.creation.cylinder if shape["kind"] == "cylinder" else trimesh.creation.cone
            mesh = make(radius=shape["radius"], height=shape["depth"], sections=shape["segments"])
            primitives.append(mesh)
        joined = trimesh.util.concatenate(primitives)
        joined.update_faces(np.arange(1, len(joined.faces)))
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "primitives.ply"
            joined.export(path)
            with self.assertRaisesRegex(ValidationError, "is not watertight"):
                validate_file(path)

if __name__ == "__main__":
    unittest.main()
