"""Behavior of the independent native export reader on synthesized fixtures."""
from __future__ import annotations

import contextlib
import importlib.util
import io
import json
import shutil
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import numpy as np
import trimesh

from scripts.validate_assets import (
    EXPECTED_COLORS, EXPECTED_OBJECT_BOUNDS, ValidationError, artifact_paths, gltf_document, main, read_manifest,
    validate_gltf_materials,
)

GLTF_AXES = np.array([[1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, -1.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0]])
HAS_OPENUSD = importlib.util.find_spec("pxr") is not None
SDF = '<?xml version="1.0"?><sdf version="1.9"><model name="m"><link name="l"><visual name="v"><geometry><mesh><uri>{uri}</uri></mesh></geometry></visual><collision name="c"><geometry><mesh><uri>{uri}</uri></mesh></geometry></collision></link></model></sdf>'


def fixture_boxes(transform: np.ndarray | None = None, shift: float = 0.0, grow: float = 0.0) -> list[tuple[str, trimesh.Trimesh]]:
    """The two boxes of `crates/simforge/tests/fixtures/asymmetric.json`, as the exporters place them."""
    boxes = []
    for name, (minimum, maximum) in zip(EXPECTED_COLORS, EXPECTED_OBJECT_BOUNDS):
        box = trimesh.creation.box(bounds=[minimum + shift, maximum + shift + grow])
        if transform is not None:
            box.apply_transform(transform)
        boxes.append((name, box))
    return boxes


def gltf_scene(colors: bool = True, normals: bool = True) -> trimesh.Scene:
    scene = trimesh.Scene()
    for name, box in fixture_boxes(GLTF_AXES):
        if colors:
            box.visual = trimesh.visual.TextureVisuals(material=trimesh.visual.material.PBRMaterial(baseColorFactor=EXPECTED_COLORS[name]))
        if normals:
            box.vertex_normals  # noqa: B018 - cache normals so the exporter writes NORMAL
        scene.add_geometry(box, node_name=name, geom_name=name)
    return scene


def write_fixture(directory: Path, uri: str = "meshes/model.glb") -> list[dict]:
    """Write every native mesh format plus an SDF bundle and return their manifest entries."""
    joined = trimesh.util.concatenate([box for _, box in fixture_boxes()])
    artifacts = []
    for fmt in ("obj", "ply", "stl"):
        joined.export(directory / f"model.{fmt}")
        artifacts.append({"format": fmt, "path": f"model.{fmt}"})
    artifacts.append({"format": "obj", "path": "material.mtl"})
    (directory / "model.glb").write_bytes(gltf_scene().export(file_type="glb"))
    artifacts.append({"format": "glb", "path": "model.glb"})
    for name, data in gltf_scene().export(file_type="gltf").items():
        (directory / name).write_bytes(data)
        artifacts.append({"format": "gltf", "path": name})
    (directory / "meshes").mkdir()
    (directory / "meshes/model.glb").write_bytes((directory / "model.glb").read_bytes())
    (directory / "model.sdf").write_text(SDF.format(uri=uri), encoding="utf-8")
    artifacts.extend({"format": "sdf", "path": path} for path in ("model.sdf", "meshes/model.glb"))
    return artifacts


def write_usdz(
    path: Path, *, up_axis: str = "Z", default_prim: bool = True, colors: dict = EXPECTED_COLORS, shift: float = 0.0, grow: float = 0.0,
    parent: str = "/Asset", points: list | None = None, counts: list | None = None, indices: list | None = None, texture: bool = False,
    preview: bool = True,
) -> Path:
    """Package the fixture as the Blender USD exporter lays it out: /Asset/<object>/<object>_mesh, bound preview materials.

    `points`, `counts` and `indices` replace the first mesh's points, face vertex counts or face vertex indices; `texture` adds a texture shader
    ahead of the preview surface; `preview=False` leaves only that texture shader.
    """
    from pxr import Sdf, Usd, UsdGeom, UsdShade, UsdUtils

    layer = path.with_suffix(".usdc")
    stage = Usd.Stage.CreateNew(str(layer))
    UsdGeom.SetStageUpAxis(stage, up_axis)
    asset = UsdGeom.Xform.Define(stage, "/Asset")
    if default_prim:
        stage.SetDefaultPrim(asset.GetPrim())
    for index, (name, box) in enumerate(fixture_boxes(shift=shift, grow=grow)):
        UsdGeom.Xform.Define(stage, f"{parent}/{name}")
        mesh = UsdGeom.Mesh.Define(stage, f"{parent}/{name}/{name}_mesh")
        first = index == 0
        mesh.CreatePointsAttr(points if first and points is not None else [tuple(map(float, point)) for point in box.vertices])
        mesh.CreateFaceVertexCountsAttr(counts if first and counts is not None else [3] * len(box.faces))
        mesh.CreateFaceVertexIndicesAttr(indices if first and indices is not None else [int(index) for index in box.faces.reshape(-1)])
        material = UsdShade.Material.Define(stage, f"/Asset/_materials/{name}")
        if texture or not preview:
            UsdShade.Shader.Define(stage, f"/Asset/_materials/{name}/albedo").CreateIdAttr("UsdUVTexture")
        if preview:
            shader = UsdShade.Shader.Define(stage, f"/Asset/_materials/{name}/surface")
            shader.CreateIdAttr("UsdPreviewSurface")
            shader.CreateInput("diffuseColor", Sdf.ValueTypeNames.Color3f).Set(tuple(colors[name][:3]))
            material.CreateSurfaceOutput().ConnectToSource(shader.ConnectableAPI(), "surface")
        UsdShade.MaterialBindingAPI.Apply(mesh.GetPrim()).Bind(material)
    stage.GetRootLayer().Save()
    if not UsdUtils.CreateNewUsdzPackage(Sdf.AssetPath(str(layer)), str(path)):
        raise RuntimeError(f"cannot package {path}")
    return path


def glb(payload: bytes, *, magic: bytes = b"glTF", version: int = 2, length_delta: int = 0, chunk_delta: int = 0, chunk_type: bytes = b"JSON") -> bytes:
    payload += b" " * (-len(payload) % 4)
    total = 20 + len(payload)
    header = magic + version.to_bytes(4, "little") + (total + length_delta).to_bytes(4, "little")
    return header + (len(payload) + chunk_delta).to_bytes(4, "little") + chunk_type + payload


class FixtureExpectationTests(unittest.TestCase):
    def test_expected_bounds_and_colors_follow_the_fixture_recipe(self) -> None:
        """The reader's expectations come from `asymmetric.json`, not from the fixtures these tests build from them."""
        recipe = json.loads((Path(__file__).resolve().parents[2] / "crates/simforge/tests/fixtures/asymmetric.json").read_text(encoding="utf-8"))
        self.assertEqual(list(EXPECTED_COLORS), [item["name"] for item in recipe["objects"]])
        for item, (minimum, maximum) in zip(recipe["objects"], EXPECTED_OBJECT_BOUNDS, strict=True):
            with self.subTest(name=item["name"]):
                transform = item["transform"]
                self.assertEqual(transform["rotation_xyz"], [0.0, 0.0, 0.0])
                (box,) = item["geometry"]["graph"]["nodes"].values()
                half = np.abs(np.asarray(box["size"]) * np.asarray(transform["scale"])) / 2
                center = np.asarray(transform["translation"])
                np.testing.assert_array_equal(minimum, center - half)
                np.testing.assert_array_equal(maximum, center + half)
                self.assertEqual(EXPECTED_COLORS[item["name"]], tuple(recipe["materials"][item["material"]]["base_color"]))


class ManifestShapeTests(unittest.TestCase):
    def write_manifest(self, document: object) -> Path:
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        directory = Path(temporary.name)
        (directory / "manifest.json").write_text(json.dumps(document), encoding="utf-8")
        return directory

    def test_non_object_manifest_is_a_validation_error(self) -> None:
        for document in ([], "manifest", 7, None):
            with self.subTest(document=document), self.assertRaisesRegex(ValidationError, "JSON object"):
                read_manifest(self.write_manifest(document))

    def test_non_object_artifact_entry_is_a_validation_error(self) -> None:
        directory = self.write_manifest({"artifacts": ["model.glb"]})
        root, manifest = read_manifest(directory)
        with self.assertRaisesRegex(ValidationError, "invalid artifact entry"):
            artifact_paths(root, manifest)

    def test_artifact_entry_needs_string_format_and_path(self) -> None:
        for entry in ({"format": 7, "path": "model.glb"}, {"format": "glb", "path": 7}):
            directory = self.write_manifest({"artifacts": [entry]})
            (directory / "model.glb").write_bytes(b"glTF")
            root, manifest = read_manifest(directory)
            with self.subTest(entry=entry), self.assertRaisesRegex(ValidationError, "invalid artifact entry"):
                artifact_paths(root, manifest)

    def test_well_formed_manifest_lists_artifacts_by_format(self) -> None:
        directory = self.write_manifest({"artifacts": [{"format": "glb", "path": "model.glb"}]})
        (directory / "model.glb").write_bytes(b"glTF")
        root, manifest = read_manifest(directory)
        self.assertEqual(artifact_paths(root, manifest), {"glb": [(directory / "model.glb").resolve()]})


class GltfDocumentTests(unittest.TestCase):
    def write(self, name: str, data: bytes) -> Path:
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        path = Path(temporary.name) / name
        path.write_bytes(data)
        return path

    def test_reads_the_json_chunk_of_a_glb_and_a_gltf_file(self) -> None:
        document = {"asset": {"version": "2.0"}, "meshes": []}
        encoded = json.dumps(document).encode("utf-8")
        self.assertEqual(gltf_document(self.write("model.glb", glb(encoded))), document)
        self.assertEqual(gltf_document(self.write("model.GLTF", encoded)), document)

    def test_rejects_a_malformed_glb_container(self) -> None:
        cases = [
            ("invalid GLB header", glb(b"{}", magic=b"glTX")),
            ("invalid GLB header", glb(b"{}", version=1)),
            ("GLB length header mismatch", glb(b"{}", length_delta=4)),
            ("missing GLB JSON chunk", glb(b"{}", chunk_type=b"BIN\0")),
            ("missing GLB JSON chunk", glb(b"{}", chunk_delta=4)),
        ]
        for message, data in cases:
            with self.subTest(data=data[:20]), self.assertRaisesRegex(ValidationError, message):
                gltf_document(self.write("model.glb", data))

    def test_undecodable_json_is_a_validation_error(self) -> None:
        for name, data in (("model.gltf", b"{"), ("model.glb", glb(b"\xff\xff\xff\xff"))):
            with self.subTest(name=name), self.assertRaisesRegex(ValidationError, "cannot inspect glTF"):
                gltf_document(self.write(name, data))

    def test_a_non_object_document_is_a_validation_error(self) -> None:
        for name, data in (("model.gltf", b"[]"), ("model.glb", glb(b"\"glTF\""))):
            with self.subTest(name=name), self.assertRaisesRegex(ValidationError, "glTF document must be a JSON object"):
                gltf_document(self.write(name, data))

    def test_misshapen_mesh_members_are_validation_errors(self) -> None:
        # The reader inspects primitives before it touches the scene, so a
        # malformed document must fail validation, never raise a traceback.
        cases = [
            ("meshes must be a list", {"meshes": {"0": {}}}),
            (r"meshes\[0\] must be an object", {"meshes": [[]]}),
            (r"meshes\[0\]\.primitives must be a list", {"meshes": [{"primitives": "triangles"}]}),
            (r"meshes\[0\]\.primitives\[1\] must be an object", {"meshes": [{"primitives": [{"attributes": {"NORMAL": 0}}, 7]}]}),
            (r"meshes\[0\]\.primitives\[0\]\.attributes must be an object", {"meshes": [{"primitives": [{"attributes": ["NORMAL"]}]}]}),
        ]
        for message, document in cases:
            path = self.write("model.gltf", json.dumps(document).encode("utf-8"))
            with self.subTest(document=document), self.assertRaisesRegex(ValidationError, message):
                validate_gltf_materials(trimesh.Scene(), path)

    def test_missing_normals_are_still_reported_on_a_well_shaped_document(self) -> None:
        path = self.write("model.gltf", json.dumps({"meshes": [{"primitives": [{"attributes": {"POSITION": 0}}]}]}).encode("utf-8"))
        with self.assertRaisesRegex(ValidationError, "lacks explicit NORMAL attributes"):
            validate_gltf_materials(trimesh.Scene(), path)


class MainTests(unittest.TestCase):
    def setUp(self) -> None:
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        (self.root / "material.mtl").write_text("newmtl red\n", encoding="utf-8")

    def run_main(self, artifacts: list[dict], *extra: str) -> tuple[int, dict]:
        (self.root / "manifest.json").write_text(json.dumps({"artifacts": artifacts}), encoding="utf-8")
        stdout = io.StringIO()
        with mock.patch.object(sys, "argv", ["validate_assets.py", str(self.root), *extra]), contextlib.redirect_stdout(stdout):
            status = main()
        report = json.loads(stdout.getvalue())
        self.assertEqual(stdout.getvalue(), json.dumps(report, indent=2, sort_keys=True) + "\n")
        return status, report

    def failed_paths(self, report: dict) -> list[str]:
        return [Path(failure["path"]).name for failure in report["failures"]]

    def test_every_native_format_of_the_fixture_passes(self) -> None:
        status, report = self.run_main(write_fixture(self.root))
        self.assertEqual((status, report["result"], report["failures"]), (0, "passed", []))
        checked = [Path(summary.get("path", summary.get("sdf", ""))).name for summary in report["native_artifacts"]]
        self.assertEqual(checked, ["model.obj", "model.ply", "model.stl", "model.glb", "model.gltf", "model.sdf", "model.glb"])
        self.assertEqual(report["native_artifacts"][-1]["source"], "SDF referenced GLB")
        self.assertEqual({summary.get("triangles") for summary in report["native_artifacts"]}, {None, 24})
        self.assertEqual(report["native_artifacts"][3]["normal_alignment_checks"], 72)
        factors = report["native_artifacts"][3]["pbr_base_color_factors"]
        self.assertEqual(set(factors), set(EXPECTED_COLORS))
        for name, color in EXPECTED_COLORS.items():
            np.testing.assert_allclose(factors[name], color, atol=0.003)
        self.assertIsNone(report["usdz"])

    def test_a_wrong_artifact_fails_and_the_others_are_still_checked(self) -> None:
        artifacts = write_fixture(self.root)
        (red_min, red_max), (blue_min, blue_max) = EXPECTED_OBJECT_BOUNDS
        # The shorter red box leaves the overall bounds unchanged, so only its component check can fail.
        short = [trimesh.creation.box(bounds=[red_min, red_max - [0.0, 0.5, 0.0]]), trimesh.creation.box(bounds=[blue_min, blue_max])]
        trimesh.util.concatenate(short).export(self.root / "model.obj")
        open_box = trimesh.util.concatenate([box for _, box in fixture_boxes()])
        open_box.update_faces(np.arange(1, len(open_box.faces)))
        open_box.export(self.root / "model.ply")
        trimesh.util.concatenate([box for _, box in fixture_boxes(shift=0.5)]).export(self.root / "model.stl")
        (self.root / "model.glb").write_bytes(gltf_scene(colors=False).export(file_type="glb"))
        for name, data in gltf_scene(normals=False).export(file_type="gltf").items():
            (self.root / name).write_bytes(data)
        status, report = self.run_main(artifacts)
        self.assertEqual((status, report["result"]), (1, "failed"))
        self.assertEqual(self.failed_paths(report), ["model.obj", "model.ply", "model.stl", "model.glb", "model.gltf"])
        errors = [failure["error"] for failure in report["failures"]]
        expected_errors = ["component 1 bounds", "component 1 is not watertight", "bounds min", "expected PBR colors", "lacks explicit NORMAL"]
        for error, expected in zip(errors, expected_errors):
            self.assertIn(expected, error)
        self.assertEqual(len(report["native_artifacts"]), 2)

    def test_an_sdf_mesh_uri_must_stay_inside_the_result(self) -> None:
        for uri, message in (("../model.glb", "safe relative path"), ("/tmp/model.glb", "safe relative path"), ("meshes/missing.glb", "referenced mesh is missing")):
            with self.subTest(uri=uri):
                shutil.rmtree(self.root / "meshes", ignore_errors=True)
                status, report = self.run_main(write_fixture(self.root, uri))
                self.assertEqual((status, self.failed_paths(report)), (1, ["model.sdf"]))
                self.assertIn(message, report["failures"][0]["error"])

    def test_a_manifest_without_native_meshes_fails(self) -> None:
        status, report = self.run_main([{"format": "obj", "path": "material.mtl"}])
        self.assertEqual(status, 1)
        self.assertEqual(report["failures"], [{"path": str(self.root), "error": "manifest lists no supported meshes"}])

    def test_a_failed_native_mesh_reports_its_error_once(self) -> None:
        for fmt, data in (("glb", b"not a GLB"), ("sdf", b"<sdf/>")):
            name = f"model.{fmt}"
            with self.subTest(name=name):
                (self.root / name).write_bytes(data)
                status, report = self.run_main([{"format": fmt, "path": name}])
                self.assertEqual((status, self.failed_paths(report)), (1, [name]))
                self.assertIn(name, report["failures"][0]["error"])

    @unittest.skipUnless(HAS_OPENUSD, "OpenUSD (pxr) is not installed")
    def test_a_blender_layout_usdz_passes_with_its_reference_composition(self) -> None:
        artifacts = write_fixture(self.root)
        variants = [
            ("nested", {"parent": "/Asset/collection"}),
            ("texture shader first", {"texture": True}),
            ("one triangle over all points", {"counts": [3], "indices": [0, 1, 2]}),
        ]
        for name, options in variants:
            with self.subTest(name=name):
                status, report = self.run_main(artifacts, "--usdz", str(write_usdz(self.root / f"{name.replace(' ', '_')}.usdz", **options)))
                self.assertEqual((status, report["failures"]), (0, []))
        status, report = self.run_main(artifacts, "--usdz", str(write_usdz(self.root / "model.usdz")))
        self.assertEqual((status, report["failures"]), (0, []))
        usdz = report["usdz"]
        self.assertEqual((usdz["default_prim"], usdz["up_axis"], usdz["usd_meshes"], usdz["material_bindings"]), ("/Asset", "Z", 2, 2))
        for summary in (usdz, usdz["reference_composition"]):
            self.assertEqual((summary["bounds_min"], summary["bounds_max"]), ([-3.5, -1.5, -5.0], [2.0, 4.0, 4.75]))
        self.assertEqual(usdz["reference_composition"]["result"], "passed")
        self.assertEqual(usdz["reference_composition"]["paths"], [f"/Asset/{name}/{name}_mesh" for name in sorted(EXPECTED_COLORS)])
        status, report = self.run_main([], "--usdz", str(self.root / "model.usdz"))
        self.assertEqual((status, self.failed_paths(report)), (1, [self.root.name]))
        self.assertEqual(report["usdz"]["reference_composition"]["result"], "passed")

    @unittest.skipUnless(HAS_OPENUSD, "OpenUSD (pxr) is not installed")
    def test_a_usdz_that_differs_from_the_fixture_fails(self) -> None:
        swapped = dict(zip(EXPECTED_COLORS, reversed(EXPECTED_COLORS.values())))
        cases = [
            ("up axis Z", {"up_axis": "Y"}),
            ("diffuseColor", {"colors": swapped}),
            ("world bounds", {"shift": 0.5}),
            ("world bounds", {"grow": 0.5}),
            ("has no points", {"points": []}),
            ("world bounds", {"points": [(0.0, 0.0, 0.0)], "counts": [3], "indices": [0, 0, 0]}),
            ("has no faces", {"counts": []}),
            ("face vertex counts sum to 3, not the 36 face vertex indices", {"counts": [3]}),
            ("face with fewer than 3 vertices", {"counts": [2, 1], "indices": [0, 1, 2]}),
            ("face vertex index outside its 8 points", {"counts": [3], "indices": [0, 1, 8]}),
            ("face vertex index outside its 8 points", {"counts": [3], "indices": [0, 1, -1]}),
            ("lacks UsdPreviewSurface", {"preview": False}),
            ("defaultPrim None to 0 mesh(es)", {"default_prim": False}),
        ]
        artifacts = write_fixture(self.root)
        for index, (message, options) in enumerate(cases):
            with self.subTest(message=message):
                usdz = write_usdz(self.root / f"case{index}.usdz", **options)
                status, report = self.run_main(artifacts, "--usdz", str(usdz))
                self.assertEqual((status, self.failed_paths(report)), (1, [usdz.name]))
                self.assertIn(message, report["failures"][0]["error"])

    def test_a_requested_usdz_without_openusd_fails(self) -> None:
        with mock.patch.dict(sys.modules, {"pxr": None}):
            for artifacts, paths in ((write_fixture(self.root), ["model.usdz"]), ([], ["model.usdz", self.root.name])):
                with self.subTest(paths=paths):
                    status, report = self.run_main(artifacts, "--usdz", str(self.root / "model.usdz"))
                    self.assertEqual((status, self.failed_paths(report)), (1, paths))
                    self.assertIsNone(report["usdz"])
                    self.assertIn("pxr/OpenUSD is unavailable", report["failures"][0]["error"])


if __name__ == "__main__":
    unittest.main()
