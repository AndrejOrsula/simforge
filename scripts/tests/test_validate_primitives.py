"""Source contract checks for the analytic primitive export oracle."""
from __future__ import annotations

import contextlib
import io
import json
import math
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import numpy as np
import trimesh

from scripts.validate_primitives import (
    SHAPES, ValidationError, check_component, gltf_materials, main, obj_materials, polygon_metrics, validate_coverage,
    validate_file,
)

ROOT = Path(__file__).resolve().parents[2]
GLTF_AXES = np.array([[1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, -1.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0]])
SDF = '<?xml version="1.0"?><sdf version="1.9"><model name="m"><link name="l">{body}</link></model></sdf>'
SDF_MESH = '<{kind} name="{kind}"><geometry><mesh><uri>{uri}</uri></mesh></geometry></{kind}>'
MTL = "newmtl material_0\nKd 0.78 0.32 0.12\nnewmtl material_1\nKd 0.08 0.62 0.58\n"
LIMITS = ("metrics use the decoded polygonal meshes; STL duplicates vertices and is welded by trimesh before topology checks; "
          "PLY/STL do not preserve materials; no smooth-cylinder/cone approximation or downstream consumer runtime is tested")
CYLINDER, CONE = SHAPES
COLORS = {shape["name"]: shape["color"] for shape in SHAPES}


def primitive_mesh(shape: dict, transform: np.ndarray | None = None) -> trimesh.Trimesh:
    """One polygonal primitive of `crates/simforge/examples/primitives.json`, placed as the native exporter places it."""
    make = trimesh.creation.cylinder if shape["kind"] == "cylinder" else trimesh.creation.cone
    mesh = make(radius=shape["radius"], height=shape["depth"], sections=shape["segments"])
    if shape["kind"] == "cone":
        mesh.apply_translation([0.0, 0.0, -shape["depth"] / 2.0])
    mesh.apply_translation(shape["center"])
    if transform is not None:
        mesh.apply_transform(transform)
    mesh.merge_vertices()
    return mesh


def sdf_text(*uris: str) -> str:
    kinds = ("visual", "collision", "visual")
    return SDF.format(body="".join(SDF_MESH.format(kind=kind, uri=uri) for kind, uri in zip(kinds, uris)))


def write_obj(path: Path, shapes: list[dict] = SHAPES) -> None:
    lines, offset = [f"mtllib {path.with_suffix('.mtl').name}"], 1
    for index, shape in enumerate(shapes):
        mesh = primitive_mesh(shape)
        lines += [f"o {shape['name']}", f"usemtl material_{index}"]
        lines += [f"v {x!r} {y!r} {z!r}" for x, y, z in mesh.vertices.tolist()]
        lines += ["f " + " ".join(str(int(vertex) + offset) for vertex in face) for face in mesh.faces]
        offset += len(mesh.vertices)
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def gltf_scene(colors: dict = COLORS) -> trimesh.Scene:
    scene = trimesh.Scene()
    for shape in SHAPES:
        mesh = primitive_mesh(shape, GLTF_AXES)
        mesh.visual = trimesh.visual.TextureVisuals(material=trimesh.visual.material.PBRMaterial(baseColorFactor=colors[shape["name"]]))
        scene.add_geometry(mesh, node_name=shape["name"], geom_name=shape["name"])
    return scene


def write_gltf(directory: Path, scene: trimesh.Scene) -> list[str]:
    """Write `primitives.gltf` with one external buffer, as the native exporter does; return the written names."""
    names = []
    for name, data in scene.export(file_type="gltf", merge_buffers=True).items():
        name = "primitives.gltf" if name.endswith(".gltf") else name
        (directory / name).write_bytes(data)
        names.append(name)
    return names


def write_fixture(directory: Path) -> list[dict]:
    """Write every native format of the primitives example as a SimForge result lays it out; return the manifest entries."""
    write_obj(directory / "primitives.obj")
    (directory / "primitives.mtl").write_text(MTL, encoding="utf-8")
    joined = trimesh.util.concatenate([primitive_mesh(shape) for shape in SHAPES])
    joined.export(directory / "primitives.ply")
    joined.export(directory / "primitives.stl")
    (directory / "primitives.glb").write_bytes(gltf_scene().export(file_type="glb"))
    gltf = write_gltf(directory, gltf_scene())
    (directory / "meshes").mkdir()
    (directory / "meshes/model.glb").write_bytes((directory / "primitives.glb").read_bytes())
    (directory / "model.sdf").write_text(sdf_text("meshes/model.glb", "meshes/model.glb"), encoding="utf-8")
    (directory / "model.config").write_text("<model/>", encoding="utf-8")
    entries = [("obj", "primitives.obj"), ("obj", "primitives.mtl"), ("ply", "primitives.ply"), ("stl", "primitives.stl")]
    entries += [("glb", "primitives.glb")] + [("gltf", name) for name in gltf]
    entries += [("sdf", name) for name in ("meshes/model.glb", "model.config", "model.sdf")]
    return [{"format": fmt, "path": path} for fmt, path in entries]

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

    def test_malformed_gltf_material_entries_are_validation_errors(self) -> None:
        def document() -> dict:
            materials = [{"pbrMetallicRoughness": {"baseColorFactor": shape["color"]}} for shape in SHAPES]
            return {"nodes": [{"name": shape["name"], "mesh": index} for index, shape in enumerate(SHAPES)],
                    "meshes": [{"primitives": [{"material": index}]} for index in range(2)], "materials": materials}
        cases = [
            ("nodes", lambda doc: doc.update(nodes=[7])),
            ("node list", lambda doc: doc.update(nodes={"name": "offset_cylinder"})),
            ("mesh", lambda doc: doc["meshes"].__setitem__(0, "mesh")),
            ("primitive list", lambda doc: doc["meshes"][0].update(primitives="primitive")),
            ("primitive", lambda doc: doc["meshes"][0].update(primitives=[3])),
            ("material", lambda doc: doc["materials"].__setitem__(0, None)),
            ("pbr", lambda doc: doc["materials"][0].update(pbrMetallicRoughness=[1])),
            ("factor", lambda doc: doc["materials"][0]["pbrMetallicRoughness"].update(baseColorFactor=["red", 0, 0, 1])),
        ]
        for label, corrupt in cases:
            with self.subTest(label):
                doc = document()
                corrupt(doc)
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


# Expected welded counts, polygonal metrics and Z-up bounds of each primitive; glTF bounds follow [x, z, -y].
EXPECTED = {
    "offset_cylinder": {"counts": (26, 48), "volume": 16.40625, "area": 36.55099973576468,
                        "bounds": ([-4.25, -1.25, -0.75], [-1.75, 1.25, 2.75]), "gltf_bounds": ([-4.25, -0.75, -1.25], [-1.75, 2.75, 1.25])},
    "offset_cone": {"counts": (10, 16), "volume": 1.4481546878700495, "area": 7.960631553875867,
                    "bounds": ([2.2, -0.8, -1.7], [3.8, 0.8, 0.7]), "gltf_bounds": ([2.2, -1.7, -0.8], [3.8, 0.7, 0.8])},
}
RECORD_KEYS = {"name", "vertices_after_weld", "triangles", "watertight", "signed_volume", "polygonal_volume", "surface_area",
               "polygonal_surface_area", "bounds_min", "bounds_max"}


class PrimitiveReportAssertions(unittest.TestCase):
    def assert_record(self, record: dict, gltf_axes: bool) -> None:
        expected = EXPECTED[record["name"]]
        self.assertEqual(set(record), RECORD_KEYS)
        self.assertEqual((record["vertices_after_weld"], record["triangles"], record["watertight"]), (*expected["counts"], True))
        self.assertAlmostEqual(record["polygonal_volume"], expected["volume"], places=12)
        self.assertAlmostEqual(record["polygonal_surface_area"], expected["area"], places=12)
        # GLB and glTF store float32 positions, so decoded metrics carry float32 rounding.
        self.assertAlmostEqual(record["signed_volume"], expected["volume"], delta=1e-5)
        self.assertAlmostEqual(record["surface_area"], expected["area"], delta=1e-5)
        low, high = expected["gltf_bounds" if gltf_axes else "bounds"]
        np.testing.assert_allclose(record["bounds_min"], low, atol=1e-6)
        np.testing.assert_allclose(record["bounds_max"], high, atol=1e-6)


class PrimitiveMainTests(PrimitiveReportAssertions):
    def setUp(self) -> None:
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name).resolve()
        self.artifacts = write_fixture(self.root)

    def write_manifest(self, document: object) -> Path:
        path = self.root / "manifest.json"
        path.write_text(json.dumps(document), encoding="utf-8")
        return path

    def run_main(self, argument: Path | None = None) -> tuple[int, dict]:
        if argument is None:
            self.write_manifest({"artifacts": self.artifacts})
        stdout = io.StringIO()
        with mock.patch.object(sys, "argv", ["validate_primitives.py", str(argument or self.root)]), contextlib.redirect_stdout(stdout):
            status = main()
        report = json.loads(stdout.getvalue())
        self.assertEqual(stdout.getvalue(), json.dumps(report, indent=2, sort_keys=True) + "\n")
        return status, report

    def main_error(self, document: object) -> str:
        self.write_manifest(document)
        with mock.patch.object(sys, "argv", ["validate_primitives.py", str(self.root)]), self.assertRaises(ValidationError) as caught:
            main()
        return str(caught.exception)

    def test_every_native_export_passes_with_metrics_and_materials(self) -> None:
        status, report = self.run_main()
        self.assertEqual((status, report["result"], report["failures"]), (0, "passed", []))
        self.assertEqual(set(report), {"result", "manifest", "reports", "failures", "limits"})
        self.assertEqual((report["manifest"], report["limits"]), (str(self.root / "manifest.json"), LIMITS))
        reports = report["reports"]
        paths = [str(self.root / name) for name in ("primitives.obj", "primitives.ply", "primitives.stl", "primitives.gltf", "primitives.glb", "model.sdf")]
        self.assertEqual([summary["path"] for summary in reports], paths)
        self.assertEqual([summary["decoded_mesh"] for summary in reports], paths[:5] + [str(self.root / "meshes/model.glb")])
        for summary, gltf_axes in zip(reports, (False, False, False, True, True, True)):
            with self.subTest(path=summary["path"]):
                self.assertEqual([record["name"] for record in summary["components"]], ["offset_cylinder", "offset_cone"])
                for record in summary["components"]:
                    self.assert_record(record, gltf_axes)
        self.assertEqual(reports[0]["diffuse_materials_by_primitive"], {"offset_cylinder": [0.78, 0.32, 0.12], "offset_cone": [0.08, 0.62, 0.58]})
        material_keys = ["diffuse_materials_by_primitive", None, None, "pbr_materials_by_primitive", "pbr_materials_by_primitive", "pbr_materials_by_primitive"]
        for summary, key in zip(reports, material_keys):
            self.assertEqual(set(summary), {"path", "decoded_mesh", "components"} | ({key} if key else set()))
        for summary in reports[3:]:
            factors = summary["pbr_materials_by_primitive"]
            self.assertEqual(set(factors), set(COLORS))
            for name, color in COLORS.items():
                np.testing.assert_allclose(factors[name], color, atol=0.003)

    def test_a_manifest_file_reads_like_its_result_directory(self) -> None:
        by_directory = self.run_main()
        self.assertEqual(self.run_main(self.root / "manifest.json"), by_directory)

    def test_a_failing_artifact_is_reported_and_the_others_are_still_checked(self) -> None:
        (self.root / "primitives.mtl").write_text("newmtl material_0\nKd 0.08 0.62 0.58\nnewmtl material_1\nKd 0.78 0.32 0.12\n", encoding="utf-8")
        open_mesh = trimesh.util.concatenate([primitive_mesh(shape) for shape in SHAPES])
        open_mesh.update_faces(np.arange(1, len(open_mesh.faces)))
        open_mesh.export(self.root / "primitives.ply")
        primitive_mesh(CYLINDER).export(self.root / "primitives.stl")
        swapped = dict(zip(COLORS, reversed(COLORS.values())))
        write_gltf(self.root, gltf_scene(swapped))
        (self.root / "model.sdf").write_text(sdf_text("meshes/../meshes/model.glb", "meshes/../meshes/model.glb"), encoding="utf-8")
        status, report = self.run_main()
        self.assertEqual((status, report["result"]), (1, "failed"))
        self.assertEqual([Path(summary["path"]).name for summary in report["reports"]], ["primitives.glb"])
        failures = {Path(failure["path"]).name: failure["error"] for failure in report["failures"]}
        self.assertEqual([failure["path"] for failure in report["failures"]],
                         [str(self.root / name) for name in ("primitives.obj", "primitives.ply", "primitives.stl", "primitives.gltf", "model.sdf")])
        self.assertEqual(failures["primitives.obj"], f"{self.root / 'primitives.obj'}: offset_cylinder diffuse color [0.08, 0.62, 0.58] != [0.78, 0.32, 0.12]")
        self.assertRegex(failures["primitives.ply"], "offset_(cylinder|cone) is not watertight after welding coincident export vertices$")
        self.assertEqual(failures["primitives.stl"], f"{self.root / 'primitives.stl'}: expected two disconnected primitive components, got 1")
        self.assertRegex(failures["primitives.gltf"], "^.*primitives.gltf: offset_cylinder PBR color .* != \\[0.78, 0.32, 0.12, 1.0\\]$")
        self.assertEqual(failures["model.sdf"], f"{self.root / 'model.sdf'}: unsafe mesh URI")

    def test_an_unreadable_material_library_is_a_reported_failure(self) -> None:
        (self.root / "primitives.mtl").rename(self.root / "material.mtl")
        self.artifacts[1]["path"] = "material.mtl"
        status, report = self.run_main()
        self.assertEqual((status, [failure["path"] for failure in report["failures"]]), (1, [str(self.root / "primitives.obj")]))
        self.assertIn("No such file or directory", report["failures"][0]["error"])
        self.assertEqual(len(report["reports"]), 5)

    def test_malformed_material_text_is_a_reported_failure(self) -> None:
        cases = [
            ("primitives.mtl", "newmtl material_0\nKd 0.78 x 0.12\nnewmtl material_1\nKd 0.08 0.62 0.58\n".encode(), "invalid Kd value"),
            ("primitives.mtl", b"newmtl material_0\nKd 0.78 0.32 0.12\xff\n", "not UTF-8"),
        ]
        original = (self.root / "primitives.mtl").read_bytes()
        for name, data, message in cases:
            with self.subTest(message):
                (self.root / name).write_bytes(data)
                status, report = self.run_main()
                self.assertEqual((status, [failure["path"] for failure in report["failures"]]), (1, [str(self.root / "primitives.obj")]))
                self.assertIn(message, report["failures"][0]["error"])
                self.assertEqual(len(report["reports"]), 5)
                (self.root / name).write_bytes(original)

    def test_sdf_mesh_references_must_be_two_matching_safe_contained_files(self) -> None:
        outside = tempfile.TemporaryDirectory()
        self.addCleanup(outside.cleanup)
        (Path(outside.name) / "model.glb").write_bytes((self.root / "primitives.glb").read_bytes())
        (self.root / "escape").symlink_to(outside.name)
        sdf = self.root / "model.sdf"
        cases = [
            ("<sdf", f"cannot parse SDF {sdf}: "),
            (sdf_text("meshes/model.glb"), f"{sdf}: expected matching visual/collision mesh URIs"),
            (sdf_text("meshes/model.glb", "primitives.glb"), f"{sdf}: expected matching visual/collision mesh URIs"),
            (sdf_text("meshes/model.glb", "meshes/model.glb", "meshes/model.glb"), f"{sdf}: expected matching visual/collision mesh URIs"),
            (sdf_text(str(self.root / "primitives.glb"), str(self.root / "primitives.glb")), f"{sdf}: unsafe mesh URI"),
            (sdf_text("../model.glb", "../model.glb"), f"{sdf}: unsafe mesh URI"),
            (sdf_text("meshes/absent.glb", "meshes/absent.glb"), f"{sdf}: missing or escaping mesh meshes/absent.glb"),
            (sdf_text("escape/model.glb", "escape/model.glb"), f"{sdf}: missing or escaping mesh escape/model.glb"),
        ]
        for text, message in cases:
            with self.subTest(text=text):
                sdf.write_text(text, encoding="utf-8")
                status, report = self.run_main()
                self.assertEqual((status, [failure["path"] for failure in report["failures"]]), (1, [str(sdf)]))
                self.assertTrue(report["failures"][0]["error"].startswith(message), report["failures"][0]["error"])
        # Empty URI elements are not references, and any other contained mesh may be named.
        sdf.write_text(sdf_text("", "primitives.glb", "primitives.glb"), encoding="utf-8")
        status, report = self.run_main()
        self.assertEqual((status, report["reports"][-1]["decoded_mesh"]), (0, str(self.root / "primitives.glb")))

    def test_an_unreadable_manifest_is_a_validation_error(self) -> None:
        absent = self.root / "absent.json"
        with mock.patch.object(sys, "argv", ["validate_primitives.py", str(absent)]), self.assertRaises(ValidationError) as caught:
            main()
        self.assertEqual(str(caught.exception), f"cannot read manifest {absent}: [Errno 2] No such file or directory: '{absent}'")
        (self.root / "manifest.json").write_text("{", encoding="utf-8")
        with mock.patch.object(sys, "argv", ["validate_primitives.py", str(self.root)]), self.assertRaises(ValidationError) as caught:
            main()
        self.assertTrue(str(caught.exception).startswith(f"cannot read manifest {self.root / 'manifest.json'}: Expecting"))

    def test_artifact_entries_need_string_fields_and_contained_files(self) -> None:
        outside = tempfile.NamedTemporaryFile(suffix=".obj")
        self.addCleanup(outside.close)
        (self.root / "link.obj").symlink_to(outside.name)
        cases = [
            ({"format": 7, "path": "primitives.obj"}, "invalid artifact entry"),
            ({"format": "obj"}, "invalid artifact entry"),
            ({"format": "obj", "path": "absent.obj"}, "missing or escaping artifact: absent.obj"),
            ({"format": "obj", "path": "meshes"}, "missing or escaping artifact: meshes"),
            ({"format": "obj", "path": "link.obj"}, "missing or escaping artifact: link.obj"),
        ]
        for entry, message in cases:
            with self.subTest(entry=entry):
                self.assertEqual(self.main_error({"artifacts": [*self.artifacts, entry]}), message)

    def test_a_non_object_manifest_or_artifact_entry_is_a_validation_error(self) -> None:
        manifest = self.root / "manifest.json"
        for document in ([], "manifest", 7, None):
            with self.subTest(document=document):
                self.assertEqual(self.main_error(document), f"manifest is not a JSON object: {manifest}")
        for artifacts in (["primitives.obj"], "primitives.obj", {"obj": "primitives.obj"}, [None]):
            with self.subTest(artifacts=artifacts):
                self.assertEqual(self.main_error({"artifacts": artifacts}), "invalid artifact entry")

    def test_a_manifest_must_cover_every_native_format(self) -> None:
        artifacts = [entry for entry in self.artifacts if entry["format"] != "stl"]
        self.assertEqual(self.main_error({"artifacts": artifacts}), "manifest stl artifacts [] != required ['.stl']")
        self.assertEqual(self.main_error({}), "manifest obj artifacts [] != required ['.mtl', '.obj']")


class CommandLineTests(unittest.TestCase):
    def run_script(self, argument: Path) -> subprocess.CompletedProcess:
        script = ROOT / "scripts/validate_primitives.py"
        return subprocess.run([sys.executable, "-B", str(script), str(argument)], capture_output=True, text=True, check=False, timeout=120)

    def test_the_script_prints_a_passing_report_and_exits_zero(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            (root / "manifest.json").write_text(json.dumps({"artifacts": write_fixture(root)}), encoding="utf-8")
            result = self.run_script(root)
        self.assertEqual((result.returncode, json.loads(result.stdout)["result"]), (0, "passed"), result.stderr)

    def test_a_manifest_error_prints_a_json_failure_and_exits_one(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            absent = Path(directory).resolve() / "manifest.json"
            result = self.run_script(absent)
        self.assertEqual((result.returncode, result.stdout), (1, ""))
        error = f"cannot read manifest {absent}: [Errno 2] No such file or directory: '{absent}'"
        self.assertEqual(result.stderr, json.dumps({"result": "failed", "error": error}, sort_keys=True) + "\n")


def tetrahedron(offset: float) -> trimesh.Trimesh:
    vertices = np.array([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]) + offset
    return trimesh.Trimesh(vertices=vertices, faces=[[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]], process=False)


class ComponentTests(PrimitiveReportAssertions):
    path = Path("primitives.ply")

    def test_exact_primitives_report_their_metrics_in_either_axis_convention(self) -> None:
        for shape in SHAPES:
            for gltf_axes in (False, True):
                with self.subTest(shape=shape["name"], gltf_axes=gltf_axes):
                    mesh = primitive_mesh(shape, GLTF_AXES if gltf_axes else None)
                    record = check_component(self.path, mesh, shape, gltf_axes)
                    self.assertEqual(record["name"], shape["name"])
                    self.assert_record(record, gltf_axes)
                    with self.assertRaisesRegex(ValidationError, f"^primitives.ply: {shape['name']} bounds .* mismatch$"):
                        check_component(self.path, mesh, shape, not gltf_axes)

    def test_counts_must_match_the_welded_polygonal_primitive(self) -> None:
        with self.assertRaisesRegex(ValidationError, "^primitives.ply: offset_cylinder has 28 welded vertices, expected 26$"):
            check_component(self.path, primitive_mesh({**CYLINDER, "segments": 13}), CYLINDER, False)
        # Closed solids with the cylinder's 26 vertices but 40 instead of 48 triangles.
        cone = trimesh.creation.cone(radius=1.0, height=1.0, sections=12)
        closed = trimesh.util.concatenate([cone, trimesh.creation.box(bounds=[[5.0, 5.0, 5.0], [6.0, 6.0, 6.0]]), tetrahedron(10.0)])
        closed.merge_vertices()
        with self.assertRaisesRegex(ValidationError, "^primitives.ply: offset_cylinder has 40 triangles, expected 48$"):
            check_component(self.path, closed, CYLINDER, False)

    def test_bounds_volume_and_area_must_match_the_polygonal_primitive(self) -> None:
        shifted = primitive_mesh(CYLINDER)
        shifted.apply_translation([0.1, 0.0, 0.0])
        inverted = primitive_mesh(CYLINDER)
        inverted.invert()
        dented = primitive_mesh(CONE)
        rim = np.flatnonzero((dented.vertices[:, 0] > 3.1) & (dented.vertices[:, 1] > 0.1))
        self.assertEqual(len(rim), 1)
        dented.vertices[rim[0], :2] = CONE["center"][:2] + (dented.vertices[rim[0], :2] - CONE["center"][:2]) * 0.9
        sheared = primitive_mesh(CONE)
        apex = int(np.argmax(sheared.vertices[:, 2]))
        sheared.vertices[apex, 0] += 0.1
        cases = [
            (shifted, CYLINDER, "offset_cylinder bounds \\[-4.15, -1.25, -0.75\\]..\\[-1.65, 1.25, 2.75\\] mismatch"),
            (inverted, CYLINDER, "offset_cylinder signed volume -16.40625\\d* != polygonal 16.40624"),
            (dented, CONE, "offset_cone signed volume 1.4[0-3]\\d* != polygonal 1.44815"),
            (sheared, CONE, "offset_cone area 7.96[1-9]\\d* != polygonal 7.96063"),
        ]
        for mesh, shape, message in cases:
            with self.subTest(message=message), self.assertRaisesRegex(ValidationError, f"^primitives.ply: {message}"):
                check_component(self.path, mesh, shape, False)

    def test_either_bound_alone_is_a_bounds_mismatch(self) -> None:
        raised, lowered = primitive_mesh(CONE), primitive_mesh(CONE)
        raised.vertices[np.argmax(raised.vertices[:, 2]), 2] = 0.8
        lowered.vertices[lowered.vertices[:, 2] < -1.6, 2] = -1.8
        cases = [(raised, "\\[2.2, -0.8, -1.7\\]..\\[3.8, 0.8, 0.8\\]"), (lowered, "\\[2.2, -0.8, -1.8\\]..\\[3.8, 0.8, 0.7\\]")]
        for mesh, bounds in cases:
            with self.subTest(bounds=bounds), self.assertRaisesRegex(ValidationError, f"^primitives.ply: offset_cone bounds {bounds} mismatch$"):
                check_component(self.path, mesh, CONE, False)

    def test_components_pair_with_primitives_by_position_not_declaration_order(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "primitives.ply"
            trimesh.util.concatenate([primitive_mesh(shape) for shape in SHAPES]).export(path)
            with mock.patch("scripts.validate_primitives.SHAPES", [CONE, CYLINDER]):
                summary = validate_file(path)
        self.assertEqual([record["name"] for record in summary["components"]], ["offset_cylinder", "offset_cone"])


class ObjMaterialTests(unittest.TestCase):
    def setUp(self) -> None:
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.obj = Path(temporary.name) / "primitives.obj"

    def materials(self, obj: str, mtl: str = MTL) -> dict:
        self.obj.write_text(obj, encoding="utf-8")
        return obj_materials(self.obj, mtl)

    def error(self, obj: str, mtl: str = MTL) -> str:
        with self.assertRaises(ValidationError) as caught:
            self.materials(obj, mtl)
        return str(caught.exception).removeprefix(f"{self.obj}: ")

    def test_bindings_report_each_primitive_diffuse_color(self) -> None:
        obj = "o offset_cylinder\nusemtl material_0\no offset_cone\nusemtl material_1\n"
        expected = {"diffuse_materials_by_primitive": {"offset_cylinder": [0.78, 0.32, 0.12], "offset_cone": [0.08, 0.62, 0.58]}}
        self.assertEqual(self.materials(obj), expected)

    def test_malformed_and_unbound_lines_are_ignored(self) -> None:
        obj = "usemtl material_1\no\no offset_cylinder\nusemtl\nusemtl material_0 extra\nusemtl material_0\no offset_cone extra\no offset_cone\nusemtl material_1\n"
        mtl = "Kd 1 1 1\nnewmtl\nnewmtl material_0 extra\n" + MTL + "Kd 0.5 0.5\nKd 0.5 0.5 0.5 0.5\n# Kd 0 0 0\nNs 10\n"
        expected = {"offset_cylinder": [0.78, 0.32, 0.12], "offset_cone": [0.08, 0.62, 0.58]}
        self.assertEqual(self.materials(obj, mtl), {"diffuse_materials_by_primitive": expected})

    def test_the_last_material_line_of_an_object_or_material_wins(self) -> None:
        obj = "o offset_cylinder\nusemtl material_1\nusemtl material_0\no offset_cone\nusemtl material_1\n"
        mtl = MTL + "newmtl material_0\nKd 0.78 0.32 0.12\n"
        self.assertEqual(self.materials(obj, "newmtl material_0\nKd 0 0 0\n" + mtl)["diffuse_materials_by_primitive"]["offset_cylinder"], [0.78, 0.32, 0.12])

    def test_every_primitive_needs_a_bound_material_with_its_color(self) -> None:
        self.assertEqual(self.error("o offset_cylinder\nusemtl material_0\no offset_cone\n"),
                         "object material bindings ['offset_cylinder'] != ['offset_cone', 'offset_cylinder']")
        self.assertEqual(self.error("o offset_cylinder\nusemtl material_0\no offset_cone\nusemtl material_1\no extra\nusemtl material_1\n"),
                         "object material bindings ['extra', 'offset_cone', 'offset_cylinder'] != ['offset_cone', 'offset_cylinder']")
        self.assertEqual(self.error("o offset_cylinder\nusemtl material_0\no offset_cone\nusemtl material_9\n"),
                         "offset_cone diffuse color None != [0.08, 0.62, 0.58]")
        obj = "o offset_cylinder\nusemtl material_0\no offset_cone\nusemtl material_1\n"
        self.assertEqual(self.error(obj, MTL.replace("0.32", "0.3201")), "offset_cylinder diffuse color [0.78, 0.3201, 0.12] != [0.78, 0.32, 0.12]")
        self.assertIn("offset_cylinder", self.materials(obj, MTL.replace("0.32", "0.32001"))["diffuse_materials_by_primitive"])


def gltf_doc() -> dict:
    return {
        "nodes": [{"name": "camera"}] + [{"name": shape["name"], "mesh": index} for index, shape in enumerate(SHAPES)],
        "meshes": [{"primitives": [{"material": index}]} for index in range(2)],
        "materials": [{"pbrMetallicRoughness": {"baseColorFactor": shape["color"]}} for shape in SHAPES],
    }


class GltfMaterialTests(unittest.TestCase):
    def error(self, doc: dict) -> str:
        with self.assertRaises(ValidationError) as caught:
            gltf_materials(doc, "model.glb")
        return str(caught.exception)

    def test_bindings_report_each_primitive_base_color(self) -> None:
        self.assertEqual(gltf_materials(gltf_doc()), {"pbr_materials_by_primitive": COLORS})
        doc = gltf_doc()
        doc["materials"][0]["pbrMetallicRoughness"]["baseColorFactor"] = [0.782, 0.318, 0.12, 1.0]
        self.assertEqual(gltf_materials(doc)["pbr_materials_by_primitive"]["offset_cylinder"], [0.782, 0.318, 0.12, 1.0])

    def test_mesh_and_material_indices_must_be_in_range(self) -> None:
        for index in (None, -1, 2, "0", 0.0):
            with self.subTest(index=index):
                doc = gltf_doc()
                doc["nodes"][1]["mesh"] = index
                self.assertEqual(self.error(doc), "model.glb: offset_cylinder has invalid mesh binding")
                doc = gltf_doc()
                doc["meshes"][1]["primitives"][0]["material"] = index
                self.assertEqual(self.error(doc), "model.glb: offset_cone has invalid material binding")

    def test_each_primitive_needs_one_primitive_with_its_color(self) -> None:
        for primitives in ([], [{"material": 0}, {"material": 0}]):
            doc = gltf_doc()
            doc["meshes"][0]["primitives"] = primitives
            self.assertEqual(self.error(doc), "model.glb: offset_cylinder expected one primitive material binding")
        doc = gltf_doc()
        del doc["materials"][1]["pbrMetallicRoughness"]
        self.assertEqual(self.error(doc), "model.glb: offset_cone PBR color None != [0.08, 0.62, 0.58, 1.0]")
        doc = gltf_doc()
        doc["materials"][1]["pbrMetallicRoughness"]["baseColorFactor"] = [0.08, 0.62, 0.584, 1.0]
        self.assertEqual(self.error(doc), "model.glb: offset_cone PBR color [0.08, 0.62, 0.584, 1.0] != [0.08, 0.62, 0.58, 1.0]")
        doc = gltf_doc()
        del doc["nodes"][2]
        self.assertEqual(self.error(doc), "model.glb: missing named primitive material bindings: ['offset_cone']")


class CoverageAndDecodingTests(unittest.TestCase):
    def test_coverage_names_extra_formats_and_misplaced_sdf_meshes(self) -> None:
        complete = {
            "obj": [Path("A.OBJ"), Path("a.mtl")], "ply": [Path("a.ply")], "stl": [Path("a.stl")],
            "gltf": [Path("a.gltf"), Path("a.bin")], "glb": [Path("a.glb")],
            "sdf": [Path("/r/model.sdf"), Path("/r/model.config"), Path("/r/meshes/model.glb")],
        }
        validate_coverage(complete)
        with self.assertRaises(ValidationError) as caught:
            validate_coverage({**complete, "usd": [Path("a.usd")]})
        required = "['glb', 'gltf', 'obj', 'ply', 'sdf', 'stl']"
        self.assertEqual(str(caught.exception), f"manifest formats ['glb', 'gltf', 'obj', 'ply', 'sdf', 'stl', 'usd'] != required {required}")
        with self.assertRaises(ValidationError) as caught:
            validate_coverage({**complete, "sdf": [Path("/r/model.sdf"), Path("/r/model.config"), Path("/r/model.glb")]})
        self.assertEqual(str(caught.exception), "manifest sdf artifacts ['model.sdf', 'model.config', 'model.glb'] != required ['meshes/model.glb', 'model.config', 'model.sdf']")

    def test_a_decoded_file_needs_exactly_the_two_primitive_meshes(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "primitives.glb").write_bytes(b"not a glb")
            with self.assertRaisesRegex(ValidationError, f"^trimesh could not decode {root / 'primitives.glb'}: "):
                validate_file(root / "primitives.glb")
            (root / "primitives.gltf").write_text('{"asset": {"version": "2.0"}}', encoding="utf-8")
            with self.assertRaisesRegex(ValidationError, f"^{root / 'primitives.gltf'}: no mesh geometry decoded$"):
                validate_file(root / "primitives.gltf")
            three = [primitive_mesh(shape) for shape in SHAPES] + [tetrahedron(10.0)]
            trimesh.util.concatenate(three).export(root / "primitives.ply")
            with self.assertRaisesRegex(ValidationError, f"^{root / 'primitives.ply'}: expected two disconnected primitive components, got 3$"):
                validate_file(root / "primitives.ply")


if __name__ == "__main__":
    unittest.main()
