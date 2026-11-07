#!/usr/bin/env python3
"""Produce real SimForge Python 0.4.0 output or independently compare GLBs.

Legacy API anchors are in a read-only checkout of the legacy SimForge repository (`validate --reference`):
simforge/generators/blender/procgen/proc_op.py (BlGeometryOp),
asset/geometry.py (BlGeometry), asset/model.py (BlModel),
generators/blender/generator.py (BlGenerator), and
core/generator/generator.py (static seed-zero collapse and output paths).
The reference pyproject.toml pins version 0.4.0. Blender 5.2.2 is the
requested runtime; this script makes no Blender 4.x compatibility claim.
"""

from __future__ import annotations

import argparse
import hashlib
import itertools
import json
import math
import os
import struct
import subprocess
import sys
from pathlib import Path
from typing import Any, ClassVar

# Match the selected legacy execution mode before importing SimForge. This
# avoids importing optional Foundry assets and disables the legacy baker.
os.environ["SF_MODULES"] = "none"
os.environ["SF_BAKER"] = "false"

DIMENSIONS = (1.25, 0.75, 2.0)
TRANSLATION = (0.4, -0.3, 0.2)
BASE_COLOR = (0.8, 0.2, 0.1, 1.0)
METALLIC = 0.25
ROUGHNESS = 0.4
REQUESTED_SEED = 17
REQUESTED_COUNT = 2
EXPECTED_BOUNDS_MIN = (-0.225, -0.8, -0.075)
EXPECTED_BOUNDS_MAX = (1.025, 1.2, 0.675)
RECORD_SCHEMA_VERSION = 2
REFERENCE_MOUNT = "/opt/reference-simforge"
REFERENCE_REVISION = "7e7e7f23ccef760743f4c1741ff8e562e08e29e9"
RUNTIME = {"blender": "5.2.2", "python": "3.13.16"}


def assert_runtime(blender_version: tuple[int, ...], python_version: tuple[int, ...]) -> None:
    """Refuse to produce legacy output outside the pinned Blender and Python runtime."""
    actual = {"blender": ".".join(map(str, blender_version[:3])), "python": ".".join(map(str, python_version[:3]))}
    if actual != RUNTIME:
        raise RuntimeError(f"legacy-produce needs the pinned runtime {RUNTIME}, found {actual}")


def reference_source_root(module_file: Path) -> Path:
    """The checkout holding the imported legacy package, which must be the reference mount."""
    source_root = module_file.parent.parent
    if source_root != Path(REFERENCE_MOUNT):
        raise RuntimeError(f"legacy SimForge must be imported from {REFERENCE_MOUNT}, not {source_root}")
    return source_root


def source_blobs(root: Path) -> dict[str, str]:
    """Git blob IDs of every regular file under `root`, outside `.git` and `__pycache__`."""
    blobs = {}
    for path in sorted(root.rglob("*")):
        relative = path.relative_to(root)
        if path.is_symlink() or not path.is_file() or {".git", "__pycache__"} & set(relative.parts):
            continue
        data = path.read_bytes()
        blobs[relative.as_posix()] = hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest()
    return blobs


def assert_provenance(record: dict[str, Any], reference: Path, revision: str = REFERENCE_REVISION) -> None:
    """Require the record to come from the mounted reference revision in the pinned runtime."""
    api = record["legacy_api"]
    if api["source_root"] != REFERENCE_MOUNT or api["module_file"] != f"{REFERENCE_MOUNT}/simforge/__init__.py":
        raise AssertionError(f"legacy module was not imported from the reference mount {REFERENCE_MOUNT}: {api['module_file']}")
    recorded_runtime = {"blender": api["blender_version"], "python": api["python_version"]}
    if recorded_runtime != RUNTIME:
        raise AssertionError(f"legacy record runtime {recorded_runtime} is not the pinned {RUNTIME}")
    listing = subprocess.run(["git", "-C", str(reference), "ls-tree", "-r", revision],
                             check=True, capture_output=True, text=True).stdout
    tracked = {}
    for line in listing.splitlines():
        meta, path = line.split("\t", 1)
        tracked[path] = meta.split()[2]
    if api["source_blobs"] != tracked:
        differing = sorted(set(tracked) ^ set(api["source_blobs"]) | {
            path for path in set(tracked) & set(api["source_blobs"]) if tracked[path] != api["source_blobs"][path]})
        raise AssertionError(f"legacy source files differ from the tracked sources of {revision}: {differing[:10]}")


def legacy_produce(output_root: Path, record_path: Path) -> None:
    """Generate the legacy asset twice through the public generator API."""
    try:
        import bpy
        import simforge
        import tomllib
        from simforge import BlGeometry, BlGeometryOp, BlModel, OpType
        from simforge import ModelFileFormat
        from simforge.generators.blender.generator import BlGenerator
    except Exception as error:
        raise RuntimeError(
            "legacy-produce requires the read-only SimForge 0.4.0 reference "
            "on PYTHONPATH inside the pinned Blender runtime"
        ) from error

    assert_runtime(bpy.app.version, sys.version_info)
    source_file = Path(simforge.__file__).resolve()
    source_root = reference_source_root(source_file)
    blobs = source_blobs(source_root)
    project = tomllib.loads(source_root.joinpath("pyproject.toml").read_text(encoding="utf-8"))
    source_version = project.get("project", {}).get("version")
    if source_version != "0.4.0" or project.get("project", {}).get("name") != "simforge":
        raise RuntimeError(
            f"expected SimForge 0.4.0 source at {source_root}, found "
            f"{project.get('project', {}).get('name')} {source_version}"
        )

    class LegacyCuboid(BlGeometryOp):
        """Create one fixed, asymmetric cuboid and a Principled PBR material."""

        OP_TYPE: ClassVar[OpType] = OpType.GENERATE

        def setup(self, geo: Any) -> None:
            # BlGeometryOp is the documented extension point. Override setup
            # directly: the base ProcOp setup is abstract in the reference API.
            x, y, z = (value / 2.0 for value in DIMENSIONS)
            vertices = [
                (-x, -y, -z),
                (x, -y, -z),
                (x, y, -z),
                (-x, y, -z),
                (-x, -y, z),
                (x, -y, z),
                (x, y, z),
                (-x, y, z),
            ]
            faces = [
                (0, 3, 2, 1),
                (4, 5, 6, 7),
                (0, 1, 5, 4),
                (1, 2, 6, 5),
                (2, 3, 7, 6),
                (3, 0, 4, 7),
            ]
            geo.mesh.from_pydata(vertices, [], faces)
            geo.obj.location = TRANSLATION

            material = bpy.data.materials.new("LegacyMigrationPaint")
            material.use_nodes = True
            principled = next(
                node for node in material.node_tree.nodes
                if node.type == "BSDF_PRINCIPLED"
            )
            principled.inputs["Base Color"].default_value = BASE_COLOR
            principled.inputs["Metallic"].default_value = METALLIC
            principled.inputs["Roughness"].default_value = ROUGHNESS
            geo.mesh.materials.append(material)

    class LegacyCuboidGeometry(BlGeometry):
        ops: list[LegacyCuboid]

    class LegacyCuboidModel(BlModel):
        """Register a concrete asset; the reference rejects its BlModel metaclass."""

    geometry = LegacyCuboidGeometry(ops=[LegacyCuboid()])
    model = LegacyCuboidModel(geo=geometry)

    output_root = output_root.resolve()
    output_root.mkdir(parents=True, exist_ok=True)
    runs: list[dict[str, Any]] = []
    for repeat in (1, 2):
        run_dir = output_root / f"legacy-repeat-{repeat}"
        generator = BlGenerator(
            outdir=run_dir,
            num_assets=REQUESTED_COUNT,
            seed=REQUESTED_SEED,
            file_format=ModelFileFormat.GLB,
            use_cache=False,
            cfg_basename=None,
        )
        generated = generator.generate(model)
        artifacts = [str(Path(filepath).resolve()) for filepath, _metadata in generated]
        if len(artifacts) != 1:
            raise AssertionError(
                f"static legacy asset must collapse count=2 to one output; got {len(artifacts)}"
            )
        expected_name = f"{model.name()}0.glb"
        if Path(artifacts[0]).name != expected_name:
            raise AssertionError(
                f"legacy static output must use effective seed-zero filename {expected_name}; "
                f"got {Path(artifacts[0]).name}"
            )
        if not Path(artifacts[0]).is_file() or Path(artifacts[0]).stat().st_size == 0:
            raise AssertionError(f"legacy GLB missing or empty: {artifacts[0]}")
        relative_artifact = Path(artifacts[0]).relative_to(output_root)
        runs.append({"artifacts": [relative_artifact.as_posix()]})

    record = {
        "schema_version": RECORD_SCHEMA_VERSION,
        "legacy_api": {
            "package": "simforge",
            "version": source_version,
            "source_root": str(source_root),
            "module_file": str(source_file),
            "blender_version": ".".join(map(str, bpy.app.version[:3])),
            "python_version": ".".join(map(str, sys.version_info[:3])),
            "source_blobs": blobs,
        },
        "requested": {"seed": REQUESTED_SEED, "count": REQUESTED_COUNT, "format": "glb"},
        "effective": {"seed": 0, "count": 1},
        "parameters": {
            "dimensions": list(DIMENSIONS),
            "translation": list(TRANSLATION),
            "base_color": list(BASE_COLOR),
            "metallic": METALLIC,
            "roughness": ROUGHNESS,
            "glb_bounds_min": list(EXPECTED_BOUNDS_MIN),
            "glb_bounds_max": list(EXPECTED_BOUNDS_MAX),
            "triangles": 12,
        },
        "runs": runs,
    }
    record_path.parent.mkdir(parents=True, exist_ok=True)
    record_path.write_text(json.dumps(record, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"record": str(record_path.resolve()), "runs": runs}, indent=2))


def _close(actual: float, expected: float, label: str, tolerance: float = 1e-5) -> None:
    if not math.isclose(actual, expected, rel_tol=tolerance, abs_tol=tolerance):
        raise AssertionError(f"{label}: expected {expected}, got {actual}")


def _read_glb_json(path: Path) -> dict[str, Any]:
    data = path.read_bytes()
    if len(data) < 20:
        raise AssertionError(f"GLB is too short: {path}")
    magic, version, total_length = struct.unpack_from("<4sII", data)
    if magic != b"glTF" or version != 2 or total_length != len(data):
        raise AssertionError(f"invalid GLB header: {path}")
    offset = 12
    while offset + 8 <= len(data):
        chunk_length, chunk_type = struct.unpack_from("<II", data, offset)
        offset += 8
        chunk = data[offset : offset + chunk_length]
        if len(chunk) != chunk_length:
            raise AssertionError(f"truncated GLB chunk: {path}")
        offset += chunk_length
        if chunk_type == 0x4E4F534A:
            value = json.loads(chunk.decode("utf-8"))
            if not isinstance(value, dict):
                raise AssertionError(f"GLB JSON chunk is not an object: {path}")
            return value
    raise AssertionError(f"GLB has no JSON chunk: {path}")


def _assert_primitive_material_binding(gltf: dict[str, Any], path: Path) -> None:
    gltf_meshes = gltf.get("meshes", [])
    primitives = [primitive for gltf_mesh in gltf_meshes for primitive in gltf_mesh.get("primitives", [])]
    if len(gltf_meshes) != 1 or not primitives or any(
        primitive.get("material") != 0 for primitive in primitives
    ):
        raise AssertionError(f"expected every GLB primitive to bind material index 0: {path}")


def _mesh_summary(path: Path) -> dict[str, Any]:
    import numpy as np
    import trimesh

    if not path.is_file() or path.stat().st_size == 0:
        raise AssertionError(f"GLB missing or empty: {path}")
    loaded = trimesh.load(path, force="scene")
    if not isinstance(loaded, trimesh.Scene) or not loaded.geometry:
        raise AssertionError(f"GLB has no decoded scene geometry: {path}")
    meshes = [geometry for geometry in loaded.geometry.values() if isinstance(geometry, trimesh.Trimesh)]
    if len(meshes) != 1:
        raise AssertionError(f"expected exactly one decoded triangle mesh, got {len(meshes)}: {path}")
    mesh = loaded.dump(concatenate=True)
    if not isinstance(mesh, trimesh.Trimesh):
        raise AssertionError(f"could not combine decoded scene meshes: {path}")
    mesh.merge_vertices()
    if not mesh.is_watertight:
        raise AssertionError(f"decoded cuboid is not watertight: {path}")
    if not mesh.is_winding_consistent or mesh.volume <= 0.0:
        raise AssertionError(f"decoded cuboid must have outward winding and positive volume: {path}")
    if len(mesh.faces) != 12:
        raise AssertionError(f"expected 12 triangles, got {len(mesh.faces)}: {path}")
    if len(mesh.vertices) != 8:
        raise AssertionError(f"expected 8 unique cuboid vertices, got {len(mesh.vertices)}: {path}")

    bounds = np.asarray(mesh.bounds, dtype=float)
    for axis, (actual, expected) in enumerate(zip(bounds[0], EXPECTED_BOUNDS_MIN)):
        _close(float(actual), expected, f"bounds min axis {axis} in {path}")
    for axis, (actual, expected) in enumerate(zip(bounds[1], EXPECTED_BOUNDS_MAX)):
        _close(float(actual), expected, f"bounds max axis {axis} in {path}")
    expected_corners = np.asarray(
        list(itertools.product(*zip(EXPECTED_BOUNDS_MIN, EXPECTED_BOUNDS_MAX))),
        dtype=float,
    )
    unmatched = list(mesh.vertices)
    for corner in expected_corners:
        matches = [
            index
            for index, vertex in enumerate(unmatched)
            if np.allclose(vertex, corner, rtol=1e-5, atol=1e-5)
        ]
        if len(matches) != 1:
            raise AssertionError(f"expected exactly one decoded vertex at {corner.tolist()}: {path}")
        unmatched.pop(matches[0])
    _close(float(mesh.volume), 1.875, f"cuboid volume in {path}")

    gltf = _read_glb_json(path)
    _assert_primitive_material_binding(gltf, path)
    materials = gltf.get("materials", [])
    if len(materials) != 1:
        raise AssertionError(f"expected exactly one GLB material, got {len(materials)}: {path}")
    pbr = materials[0].get("pbrMetallicRoughness")
    if not isinstance(pbr, dict):
        raise AssertionError(f"GLB material lacks metallic-roughness PBR values: {path}")
    color = np.asarray(pbr.get("baseColorFactor", []), dtype=float)
    if color.shape != (4,):
        raise AssertionError(f"GLB material has invalid baseColorFactor: {path}")
    for channel, (actual, expected) in enumerate(zip(color, BASE_COLOR)):
        _close(float(actual), expected, f"base color channel {channel} in {path}")
    metallic = float(pbr.get("metallicFactor", 1.0))
    roughness = float(pbr.get("roughnessFactor", 1.0))
    _close(metallic, METALLIC, f"metallic in {path}")
    _close(roughness, ROUGHNESS, f"roughness in {path}")
    decoded_material = getattr(meshes[0].visual, "material", None)
    if decoded_material is None or not hasattr(decoded_material, "metallicFactor"):
        raise AssertionError(f"trimesh did not decode the GLB PBR material: {path}")
    return {
        "bounds_min": bounds[0].tolist(),
        "bounds_max": bounds[1].tolist(),
        "triangles": len(mesh.faces),
        "watertight": bool(mesh.is_watertight),
        "base_color": color.tolist(),
        "metallic": metallic,
        "roughness": roughness,
    }


def _assert_recipe_contract(recipe: dict[str, Any]) -> None:
    expected_metadata = {
        "migration_fixture": "actual-simforge-python-0.4.0-api",
        "legacy_requested_seed": "17",
        "legacy_requested_count": "2",
        "legacy_static_seed_zero_collapse": "true",
    }
    expected_material = {
        "base_color": list(BASE_COLOR),
        "metallic": METALLIC,
        "roughness": ROUGHNESS,
    }
    if (recipe.get("schema_version"), recipe.get("kind"), recipe.get("generator")) != (
        1,
        "model",
        "native",
    ):
        raise AssertionError("recipe must be schema v1 native model")
    if recipe.get("name") != "legacy_migration_cuboid":
        raise AssertionError("recipe name drifted from the legacy migration fixture")
    objects = recipe.get("objects")
    if not isinstance(objects, list) or len(objects) != 1:
        raise AssertionError("recipe must contain exactly one object")
    obj = objects[0]
    geometry = obj.get("geometry", {})
    graph = geometry.get("graph", {})
    nodes = graph.get("nodes", {})
    if (
        obj.get("name") != "legacy_migration_cuboid"
        or geometry.get("kind") != "graph"
        or graph.get("schema_version") != 1
        or graph.get("output") != "cuboid"
        or nodes != {"cuboid": {"op": "Cube", "size": list(DIMENSIONS)}}
    ):
        raise AssertionError("recipe geometry must be the fixed asymmetric cuboid")
    if obj.get("transform") != {
        "translation": list(TRANSLATION),
        "rotation_xyz": [0.0, 0.0, 0.0],
        "scale": [1.0, 1.0, 1.0],
    }:
        raise AssertionError("recipe transform drifted from the legacy fixture")
    if obj.get("material") != "paint" or recipe.get("materials") != {"paint": expected_material}:
        raise AssertionError("recipe material drifted from the legacy Principled PBR values")
    if recipe.get("metadata") != expected_metadata:
        raise AssertionError("recipe migration metadata drifted from the fixture contract")


def _confined_artifact(root: Path, relative_path: str, label: str) -> Path:
    relative = Path(relative_path)
    if relative.is_absolute():
        raise AssertionError(f"{label} path must be relative: {relative_path}")
    root = root.resolve()
    path = (root / relative).resolve()
    if not path.is_relative_to(root):
        raise AssertionError(f"{label} path escapes its artifact root: {relative_path}")
    return path


def _resolve_native_directory(
    recorded_directory: str,
    generation_cwd: Path,
    recorded_native_cwd: Path | None = None,
) -> Path:
    directory = Path(recorded_directory)
    local_cwd = generation_cwd.resolve()
    recorded_root = None
    if recorded_native_cwd is not None:
        if not recorded_native_cwd.is_absolute():
            raise AssertionError("--recorded-native-cwd must be an absolute path")
        recorded_root = recorded_native_cwd.resolve()
    if directory.is_absolute():
        if recorded_native_cwd is None:
            return directory
        original_directory = directory.resolve()
        assert recorded_root is not None
        if not original_directory.is_relative_to(recorded_root):
            raise AssertionError(
                f"native directory {original_directory} is outside recorded cwd {recorded_root}"
            )
        relative_directory = original_directory.relative_to(recorded_root)
        mapped_directory = (local_cwd / relative_directory).resolve()
        if not mapped_directory.is_relative_to(local_cwd):
            raise AssertionError(
                f"mapped native directory escapes local cwd {local_cwd}: {mapped_directory}"
            )
        return mapped_directory
    mapped_directory = (local_cwd / directory).resolve()
    if recorded_root is not None and not mapped_directory.is_relative_to(local_cwd):
        raise AssertionError(
            f"mapped native directory escapes local cwd {local_cwd}: {mapped_directory}"
        )
    return mapped_directory


def _native_artifacts(
    result_path: Path,
    generation_cwd: Path,
    expected_seeds: list[int],
    recorded_native_cwd: Path | None = None,
) -> list[Path]:
    records = json.loads(result_path.read_text(encoding="utf-8"))
    if not isinstance(records, list) or len(records) != len(expected_seeds):
        raise AssertionError(f"expected {len(expected_seeds)} native CLI records in {result_path}")
    paths = []
    for record, expected_seed in zip(records, expected_seeds):
        manifest = record["manifest"]
        if manifest["seed"] != expected_seed:
            raise AssertionError(f"expected native seed {expected_seed}, got {manifest['seed']}")
        if record.get("cache_hit") is not False:
            raise AssertionError(f"native run must be uncached: {result_path}")
        artifacts = [item for item in manifest["artifacts"] if item["format"] == "glb"]
        if len(artifacts) != 1:
            raise AssertionError(f"expected exactly one GLB in native record: {result_path}")
        directory = _resolve_native_directory(
            record["directory"], generation_cwd, recorded_native_cwd
        )
        path = _confined_artifact(directory, artifacts[0]["path"], "native artifact")
        if not path.is_file() or path.stat().st_size == 0:
            raise AssertionError(f"native GLB missing or empty: {path}")
        paths.append(path)
    return paths


def _assert_same_summary(left: dict[str, Any], right: dict[str, Any], label: str) -> None:
    if left["triangles"] != right["triangles"] or left["watertight"] != right["watertight"]:
        raise AssertionError(f"{label}: topology differs")
    for key in ("bounds_min", "bounds_max", "base_color"):
        if len(left[key]) != len(right[key]):
            raise AssertionError(f"{label}: {key} length differs")
        for index, (actual, expected) in enumerate(zip(left[key], right[key])):
            _close(float(actual), float(expected), f"{label} {key}[{index}]")
    for key in ("metallic", "roughness"):
        _close(float(left[key]), float(right[key]), f"{label} {key}")


def validate(
    legacy_record_path: Path,
    recipe_path: Path,
    legacy_output_root: Path,
    native_result_path: Path,
    native_generation_cwd: Path,
    native_repeat_result_path: Path,
    native_repeat_generation_cwd: Path,
    reference: Path,
    recorded_native_cwd: Path | None = None,
) -> None:
    recipe = json.loads(recipe_path.read_text(encoding="utf-8"))
    if not isinstance(recipe, dict):
        raise AssertionError("recipe JSON must be an object")
    _assert_recipe_contract(recipe)
    record = json.loads(legacy_record_path.read_text(encoding="utf-8"))
    if record.get("schema_version") != RECORD_SCHEMA_VERSION or record["legacy_api"]["version"] != "0.4.0":
        raise AssertionError("legacy record must identify actual SimForge 0.4.0 API output")
    assert_provenance(record, reference)
    if record["requested"] != {"seed": REQUESTED_SEED, "count": REQUESTED_COUNT, "format": "glb"}:
        raise AssertionError(f"unexpected legacy request contract: {record['requested']}")
    if record["effective"] != {"seed": 0, "count": 1}:
        raise AssertionError(f"legacy static seed/count collapse changed: {record['effective']}")
    expected_parameters = {
        "dimensions": list(DIMENSIONS),
        "translation": list(TRANSLATION),
        "base_color": list(BASE_COLOR),
        "metallic": METALLIC,
        "roughness": ROUGHNESS,
        "glb_bounds_min": list(EXPECTED_BOUNDS_MIN),
        "glb_bounds_max": list(EXPECTED_BOUNDS_MAX),
        "triangles": 12,
    }
    if record["parameters"] != expected_parameters:
        raise AssertionError(f"legacy record parameters differ from fixture: {record['parameters']}")
    if len(record["runs"]) != 2 or any(len(run["artifacts"]) != 1 for run in record["runs"]):
        raise AssertionError("legacy producer must record two repeat runs with one returned artifact each")

    legacy_paths = [
        _confined_artifact(legacy_output_root, run["artifacts"][0], "legacy artifact")
        for run in record["runs"]
    ]
    legacy_summaries = [_mesh_summary(path) for path in legacy_paths]
    _assert_same_summary(legacy_summaries[0], legacy_summaries[1], "legacy repeat runs")

    native_paths = _native_artifacts(
        native_result_path, native_generation_cwd, [17, 18], recorded_native_cwd
    )
    native_repeat_paths = _native_artifacts(
        native_repeat_result_path,
        native_repeat_generation_cwd,
        [17, 18],
        recorded_native_cwd,
    )
    native_summaries = [_mesh_summary(path) for path in native_paths]
    native_repeat_summaries = [_mesh_summary(path) for path in native_repeat_paths]
    for first, repeated in zip(native_summaries, native_repeat_summaries):
        _assert_same_summary(first, repeated, "native repeat runs")
    _assert_same_summary(native_summaries[0], native_summaries[1], "native seeds 17 and 18")
    _assert_same_summary(legacy_summaries[0], native_summaries[0], "legacy vs native")

    print(json.dumps({
        "result": "passed",
        "comparison": "actual legacy Blender GLB vs native Rust GLB via trimesh",
        "legacy_requested": record["requested"],
        "legacy_returned": 1,
        "legacy_effective_seed": 0,
        "native_seeds": [17, 18],
        "legacy_repeat": legacy_summaries[0],
        "native": native_summaries[0],
        "legacy_reference_revision": REFERENCE_REVISION,
        "byte_equality_required": False,
    }, indent=2))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    subparsers = parser.add_subparsers(dest="mode", required=True)
    producer = subparsers.add_parser("legacy-produce")
    producer.add_argument("--out", type=Path, required=True)
    producer.add_argument("--record", type=Path, required=True)
    checker = subparsers.add_parser("validate")
    checker.add_argument("--legacy-record", type=Path, required=True)
    checker.add_argument("--recipe", type=Path, required=True)
    checker.add_argument("--legacy-out", type=Path, required=True)
    checker.add_argument("--native-result", type=Path, required=True)
    checker.add_argument("--native-cwd", type=Path, required=True)
    checker.add_argument("--native-repeat-result", type=Path, required=True)
    checker.add_argument("--native-repeat-cwd", type=Path, required=True)
    checker.add_argument("--recorded-native-cwd", type=Path)
    checker.add_argument("--reference", type=Path, required=True,
                         help=f"host checkout of the legacy reference holding revision {REFERENCE_REVISION}")
    argv = sys.argv[1:]
    if "--" in argv:
        argv = argv[argv.index("--") + 1 :]
    args = parser.parse_args(argv)
    if args.mode == "legacy-produce":
        legacy_produce(args.out, args.record)
    else:
        validate(
            args.legacy_record,
            args.recipe,
            args.legacy_out,
            args.native_result,
            args.native_cwd,
            args.native_repeat_result,
            args.native_repeat_cwd,
            args.reference,
            args.recorded_native_cwd,
        )
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as error:
        print(f"legacy migration smoke failed: {error}", file=sys.stderr)
        raise
