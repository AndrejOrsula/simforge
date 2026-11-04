#!/usr/bin/env python3
"""Independently decode native SimForge exports and assert fixture geometry."""

from __future__ import annotations

import argparse
import json
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

import numpy as np
import trimesh


EXPECTED_OBJECT_BOUNDS = [
    (np.array([0.0, -1.5, -5.0]), np.array([2.0, 2.5, 1.0])),
    (np.array([-3.5, 0.0, 3.25]), np.array([-2.5, 4.0, 4.75])),
]
EXPECTED_COLORS = {
    "wide_red_box": (0.8, 0.1, 0.2, 1.0),
    "mirrored_blue_box": (0.1, 0.3, 0.9, 1.0),
}
TOLERANCE = 2e-5


class ValidationError(RuntimeError):
    pass


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValidationError(message)


def read_manifest(path: Path) -> tuple[Path, dict]:
    manifest_path = path / "manifest.json" if path.is_dir() else path
    try:
        manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise ValidationError(f"cannot read manifest {manifest_path}: {error}") from error
    require(isinstance(manifest, dict), f"manifest is not a JSON object: {manifest_path}")
    require(isinstance(manifest.get("artifacts"), list), "manifest lacks artifacts list")
    return manifest_path.parent, manifest


def artifact_paths(root: Path, manifest: dict) -> dict[str, list[Path]]:
    result: dict[str, list[Path]] = {}
    for artifact in manifest["artifacts"]:
        require(isinstance(artifact, dict), "invalid artifact entry")
        fmt = artifact.get("format")
        relative = artifact.get("path")
        require(isinstance(fmt, str) and isinstance(relative, str), "invalid artifact entry")
        candidate = (root / relative).resolve()
        require(candidate.is_relative_to(root.resolve()), f"artifact escapes result directory: {relative}")
        require(candidate.is_file(), f"missing artifact: {relative}")
        result.setdefault(fmt, []).append(candidate)
    return result


def load_scene(path: Path) -> trimesh.Scene:
    try:
        loaded = trimesh.load(path, force="scene", process=False)
    except Exception as error:  # trimesh raises format-specific parser exceptions
        raise ValidationError(f"trimesh could not decode {path}: {error}") from error
    require(isinstance(loaded, trimesh.Scene), f"decoder did not produce a scene: {path}")
    require(bool(loaded.geometry), f"decoded scene is empty: {path}")
    return loaded


def flatten_meshes(scene: trimesh.Scene) -> list[tuple[str, trimesh.Trimesh]]:
    meshes = []
    for name in scene.graph.nodes_geometry:
        transform, geometry_name = scene.graph.get(name)
        geometry = scene.geometry[geometry_name].copy()
        geometry.apply_transform(transform)
        geometry.merge_vertices()
        meshes.append((str(name), geometry))
    require(meshes, "decoded scene contains no mesh nodes")
    return meshes


def bounds_of(meshes: list[tuple[str, trimesh.Trimesh]]) -> tuple[np.ndarray, np.ndarray]:
    points = [mesh.vertices for _, mesh in meshes if len(mesh.vertices)]
    require(points, "decoded meshes have no vertices")
    joined = np.vstack(points)
    return joined.min(axis=0), joined.max(axis=0)


def expected_bounds(gltf_coordinates: bool) -> tuple[np.ndarray, np.ndarray, list[tuple[np.ndarray, np.ndarray]]]:
    if not gltf_coordinates:
        bounds = EXPECTED_OBJECT_BOUNDS
    else:
        rotation = np.array([[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]])
        bounds = []
        for minimum, maximum in EXPECTED_OBJECT_BOUNDS:
            corners = np.array(
                [[x, y, z] for x in (minimum[0], maximum[0])
                 for y in (minimum[1], maximum[1]) for z in (minimum[2], maximum[2])]
            ) @ rotation.T
            bounds.append((corners.min(axis=0), corners.max(axis=0)))
    return (
        np.min(np.array([item[0] for item in bounds]), axis=0),
        np.max(np.array([item[1] for item in bounds]), axis=0),
        bounds,
    )


def validate_mesh_geometry(path: Path, gltf_coordinates: bool) -> tuple[trimesh.Scene, dict]:
    scene = load_scene(path)
    meshes = flatten_meshes(scene)
    minimum, maximum = bounds_of(meshes)
    expected_min, expected_max, expected_components = expected_bounds(gltf_coordinates)
    require(np.allclose(minimum, expected_min, atol=TOLERANCE), f"{path}: bounds min {minimum.tolist()} != {expected_min.tolist()}")
    require(np.allclose(maximum, expected_max, atol=TOLERANCE), f"{path}: bounds max {maximum.tolist()} != {expected_max.tolist()}")

    components = []
    triangle_count = 0
    for name, mesh in meshes:
        require(len(mesh.faces) > 0, f"{path}: mesh {name!r} has no triangles")
        require(np.isfinite(mesh.vertices).all(), f"{path}: mesh {name!r} has nonfinite vertices")
        triangle_count += len(mesh.faces)
        pieces = mesh.split(only_watertight=False, repair=False)
        components.extend(pieces)
    require(len(components) == 2, f"{path}: expected two disconnected boxes, got {len(components)}")
    actual_components = sorted(components, key=lambda mesh: tuple(mesh.bounds[0]))
    for index, (mesh, (want_min, want_max)) in enumerate(zip(actual_components, sorted(expected_components, key=lambda item: tuple(item[0])))):
        require(mesh.is_watertight, f"{path}: component {index} is not watertight")
        require(np.allclose(mesh.bounds[0], want_min, atol=TOLERANCE) and np.allclose(mesh.bounds[1], want_max, atol=TOLERANCE), f"{path}: component {index} bounds {mesh.bounds.tolist()} do not match fixture")
        require(mesh.volume > 0.0, f"{path}: component {index} winding is inward (signed volume {mesh.volume})")
    return scene, {
        "path": str(path),
        "mesh_nodes": len(meshes),
        "components": len(components),
        "triangles": triangle_count,
        "bounds_min": minimum.tolist(),
        "bounds_max": maximum.tolist(),
        "orientation": "two watertight components, positive signed volume",
    }


def material_factor(material) -> tuple[float, ...] | None:
    if material is None:
        return None
    color = getattr(material, "baseColorFactor", None)
    if color is None:
        return None
    values = np.asarray(color, dtype=float).reshape(-1)
    if values.max(initial=0.0) > 1.0:
        values /= 255.0
    return tuple(float(value) for value in values)


def gltf_document(path: Path) -> dict:
    try:
        if path.suffix.lower() == ".gltf":
            document = json.loads(path.read_text(encoding="utf-8"))
        else:
            data = path.read_bytes()
            require(data[:4] == b"glTF" and int.from_bytes(data[4:8], "little") == 2, f"{path}: invalid GLB header")
            require(int.from_bytes(data[8:12], "little") == len(data), f"{path}: GLB length header mismatch")
            chunk_length = int.from_bytes(data[12:16], "little")
            require(data[16:20] == b"JSON" and 20 + chunk_length <= len(data), f"{path}: missing GLB JSON chunk")
            document = json.loads(data[20 : 20 + chunk_length].decode("utf-8").rstrip(" \t\r\n\0"))
    except (OSError, UnicodeDecodeError, json.JSONDecodeError, IndexError) as error:
        raise ValidationError(f"cannot inspect glTF document {path}: {error}") from error
    require(isinstance(document, dict), f"{path}: glTF document must be a JSON object")
    return document


def member(value, kind: type, path: Path, where: str):
    """Return a glTF member of the expected JSON shape, or fail validation."""
    names = {list: "a list", dict: "an object"}
    require(isinstance(value, kind), f"{path}: glTF {where} must be {names[kind]}")
    return value


def gltf_primitives(document: dict, path: Path) -> list[dict]:
    """Every mesh primitive, with `attributes` checked to be an object."""
    primitives = []
    for m, mesh in enumerate(member(document.get("meshes", []), list, path, "meshes")):
        mesh = member(mesh, dict, path, f"meshes[{m}]")
        for p, primitive in enumerate(member(mesh.get("primitives", []), list, path, f"meshes[{m}].primitives")):
            primitive = member(primitive, dict, path, f"meshes[{m}].primitives[{p}]")
            member(primitive.get("attributes", {}), dict, path, f"meshes[{m}].primitives[{p}].attributes")
            primitives.append(primitive)
    return primitives


def validate_gltf_materials(scene: trimesh.Scene, path: Path) -> dict:
    document = gltf_document(path)
    primitives = gltf_primitives(document, path)
    require(primitives and all("NORMAL" in primitive.get("attributes", {}) for primitive in primitives), f"{path}: glTF mesh lacks explicit NORMAL attributes")
    found: dict[str, tuple[float, ...]] = {}
    normal_checks = 0
    for node in scene.graph.nodes_geometry:
        _, geometry_name = scene.graph.get(node)
        mesh = scene.geometry[geometry_name]
        # Blender uses generic mesh datablock names (for example, Mesh_1), while
        # the object identity lives on the glTF scene node.
        name = str(node)
        visual = mesh.visual
        material = getattr(visual, "material", None)
        factor = material_factor(material)
        if name in EXPECTED_COLORS and factor is not None:
            found[name] = factor
        require(len(mesh.faces) > 0, f"{path}: mesh {name!r} has no triangles")
        normals = np.asarray(mesh.vertex_normals, dtype=float)
        if normals.shape == mesh.vertices.shape:
            face_normals = mesh.face_normals
            tri_normals = normals[mesh.faces]
            alignment = np.einsum("ij,ikj->ik", face_normals, tri_normals)
            require(float(alignment.min()) > 0.0, f"{path}: normals disagree with triangle winding")
            normal_checks += int(alignment.size)
    require(len(found) == 2, f"{path}: expected PBR colors for both named glTF meshes; got {found}")
    for name, expected in EXPECTED_COLORS.items():
        require(np.allclose(found[name], expected, atol=0.003), f"{path}: {name} baseColorFactor {found[name]} != {expected}")
    require(normal_checks > 0, f"{path}: glTF contained no vertex normals to verify")
    return {"pbr_base_color_factors": found, "normal_alignment_checks": normal_checks}


def validate_sdf(root: Path, sdf_file: Path) -> tuple[Path, dict]:
    try:
        tree = ET.parse(sdf_file)
    except (OSError, ET.ParseError) as error:
        raise ValidationError(f"cannot parse SDF {sdf_file}: {error}") from error
    uris = [element.text for element in tree.findall(".//uri") if element.text]
    require(uris, f"{sdf_file}: no mesh URI")
    require(all(not Path(uri).is_absolute() and ".." not in Path(uri).parts for uri in uris), f"{sdf_file}: mesh URI is not a safe relative path")
    require(len(set(uris)) == 1, f"{sdf_file}: visual and collision mesh URIs differ: {uris}")
    glb = (sdf_file.parent / uris[0]).resolve()
    require(glb.is_relative_to(root.resolve()), f"{sdf_file}: mesh URI escapes result directory")
    require(glb.is_file(), f"{sdf_file}: referenced mesh is missing: {uris[0]}")
    return glb, {"sdf": str(sdf_file), "mesh_uri": uris[0], "resolved_mesh": str(glb), "runtime": "XML reference verified; Gazebo runtime not tested"}


def validate_usdz(path: Path) -> dict:
    try:
        from pxr import Usd, UsdGeom
    except ImportError as error:
        raise ValidationError(f"--usdz requested but pxr/OpenUSD is unavailable: {error}") from error
    stage = Usd.Stage.Open(str(path))
    require(stage is not None, f"OpenUSD could not open {path}")
    default_prim = stage.GetDefaultPrim()
    up_axis = UsdGeom.GetStageUpAxis(stage)
    # BLR's UsdExporter does not set an up axis. This produced Blender stage
    # declares Z-up; assert its metadata instead of silently rotating bounds.
    require(up_axis == "Z", f"{path}: expected Blender USD stage up axis Z, got {up_axis!r}")
    meshes = [prim for prim in stage.Traverse() if prim.IsA(UsdGeom.Mesh)]
    require(len(meshes) == 2, f"{path}: expected two UsdGeom.Mesh prims, got {len(meshes)}")
    cache = UsdGeom.BBoxCache(Usd.TimeCode.Default(), [UsdGeom.Tokens.default_, UsdGeom.Tokens.render])
    object_bounds = {}
    materials = {}
    for prim in meshes:
        object_name, material, bounds = inspect_usd_mesh(path, prim, cache)
        materials[object_name] = material
        object_bounds[object_name] = bounds
    require(set(object_bounds) == set(EXPECTED_COLORS), f"{path}: USD object names do not match fixture: {sorted(object_bounds)}")
    minimum, maximum = require_usd_fixture_bounds(path, object_bounds)
    summary = {"path": str(path), "default_prim": str(default_prim.GetPath()) if default_prim else None, "up_axis": up_axis, "usd_meshes": len(meshes), "material_bindings": len(meshes), "materials": materials, "bounds_min": minimum.tolist(), "bounds_max": maximum.tolist(), "runtime": "OpenUSD stage inspection only; Isaac Lab not tested"}
    try:
        summary["reference_composition"] = validate_usdz_reference(path, default_prim)
    except ValidationError as error:
        summary["reference_composition"] = {"result": "failed", "error": str(error)}
    return summary


def preview_surface(path: Path, material):
    from pxr import UsdShade

    for child in material.GetPrim().GetChildren():
        if child.IsA(UsdShade.Shader) and UsdShade.Shader(child).GetIdAttr().Get() == "UsdPreviewSurface":
            return UsdShade.Shader(child)
    raise ValidationError(f"{path}: material {material.GetPath()} lacks UsdPreviewSurface")


def inspect_usd_mesh(path: Path, prim, cache) -> tuple[str, str, tuple[np.ndarray, np.ndarray]]:
    """Check one fixture mesh prim and return its object name, bound material path and world bounds."""
    from pxr import UsdGeom, UsdShade

    mesh = UsdGeom.Mesh(prim)
    point_count = len(mesh.GetPointsAttr().Get() or [])
    counts = list(mesh.GetFaceVertexCountsAttr().Get() or [])
    indices = list(mesh.GetFaceVertexIndicesAttr().Get() or [])
    require(point_count > 0, f"{path}: mesh {prim.GetPath()} has no points")
    require(len(counts) > 0, f"{path}: mesh {prim.GetPath()} has no faces")
    require(min(counts) >= 3, f"{path}: mesh {prim.GetPath()} has a face with fewer than 3 vertices")
    require(sum(counts) == len(indices), f"{path}: mesh {prim.GetPath()} face vertex counts sum to {sum(counts)}, not the {len(indices)} face vertex indices")
    require(all(0 <= index < point_count for index in indices), f"{path}: mesh {prim.GetPath()} has a face vertex index outside its {point_count} points")
    object_name = str(prim.GetPath()).split("/")[-2]
    require(object_name in {"wide_red_box", "mirrored_blue_box"}, f"{path}: unexpected USD object {object_name!r}")
    bound, _ = UsdShade.MaterialBindingAPI(prim).ComputeBoundMaterial()
    require(bool(bound), f"{path}: mesh {prim.GetPath()} has no bound material")
    base_color = preview_surface(path, bound).GetInput("diffuseColor").Get()
    require(base_color is not None, f"{path}: material {bound.GetPath()} lacks diffuseColor")
    expected_color = EXPECTED_COLORS[object_name][:3]
    require(np.allclose(np.asarray(base_color), expected_color, atol=0.003), f"{path}: {object_name} diffuseColor {list(base_color)} != {expected_color}")
    bounds = cache.ComputeWorldBound(prim).ComputeAlignedRange()
    return object_name, str(bound.GetPath()), (np.asarray(bounds.GetMin(), dtype=float), np.asarray(bounds.GetMax(), dtype=float))


def require_usd_fixture_bounds(path: Path, object_bounds: dict[str, tuple[np.ndarray, np.ndarray]]) -> tuple[np.ndarray, np.ndarray]:
    for object_name, index in (("wide_red_box", 0), ("mirrored_blue_box", 1)):
        actual_min, actual_max = object_bounds[object_name]
        expected_min, expected_max = EXPECTED_OBJECT_BOUNDS[index]
        require(np.allclose(actual_min, expected_min, atol=TOLERANCE) and np.allclose(actual_max, expected_max, atol=TOLERANCE), f"{path}: {object_name} world bounds {actual_min.tolist()}..{actual_max.tolist()} differ from fixture")
    minimum = np.min(np.asarray([pair[0] for pair in object_bounds.values()]), axis=0)
    maximum = np.max(np.asarray([pair[1] for pair in object_bounds.values()]), axis=0)
    return minimum, maximum


def validate_usdz_reference(path: Path, default_prim) -> dict:
    from pxr import Usd, UsdGeom, UsdShade

    consumer = Usd.Stage.CreateInMemory()
    asset = UsdGeom.Xform.Define(consumer, "/Asset").GetPrim()
    asset.GetReferences().AddReference(str(path))
    consumer.Load()
    meshes = [prim for prim in consumer.Traverse() if prim.IsA(UsdGeom.Mesh)]
    require(len(meshes) == 2, f"fresh stage reference resolved USDZ defaultPrim {str(default_prim.GetPath()) if default_prim else None!r} to {len(meshes)} mesh(es); expected two")
    cache = UsdGeom.BBoxCache(Usd.TimeCode.Default(), [UsdGeom.Tokens.default_, UsdGeom.Tokens.render])
    actual = {}
    for prim in meshes:
        object_name = str(prim.GetPath()).split("/")[-2]
        require(object_name in {"wide_red_box", "mirrored_blue_box"}, f"fresh stage reference composed unexpected mesh {prim.GetPath()}")
        bounds = cache.ComputeWorldBound(prim).ComputeAlignedRange()
        actual[object_name] = (np.asarray(bounds.GetMin(), dtype=float), np.asarray(bounds.GetMax(), dtype=float))
        bound, _ = UsdShade.MaterialBindingAPI(prim).ComputeBoundMaterial()
        require(bool(bound), f"fresh stage reference lost material binding on {prim.GetPath()}")
    require(set(actual) == set(EXPECTED_COLORS), f"fresh stage reference composed mesh names {sorted(actual)}")
    for object_name, index in (("wide_red_box", 0), ("mirrored_blue_box", 1)):
        minimum, maximum = actual[object_name]
        expected_min, expected_max = EXPECTED_OBJECT_BOUNDS[index]
        require(np.allclose(minimum, expected_min, atol=TOLERANCE) and np.allclose(maximum, expected_max, atol=TOLERANCE), f"fresh stage reference {object_name} bounds {minimum.tolist()}..{maximum.tolist()} differ from fixture")
    minimum = np.min(np.asarray([bounds[0] for bounds in actual.values()]), axis=0)
    maximum = np.max(np.asarray([bounds[1] for bounds in actual.values()]), axis=0)
    return {"result": "passed", "referenced_meshes": len(meshes), "paths": sorted(str(prim.GetPath()) for prim in meshes), "bounds_min": minimum.tolist(), "bounds_max": maximum.tolist()}


def validate_native_mesh(path: Path, fmt: str) -> dict:
    gltf = fmt in ("glb", "gltf")
    _, summary = validate_mesh_geometry(path, gltf_coordinates=gltf)
    if gltf:
        summary.update(validate_gltf_materials(load_scene(path), path))
        summary["coordinate_convention"] = "glTF Y-up via BLR GltfExporter default export_yup=true: [x, z, -y]"
    return summary


def validate_native_meshes(artifacts: dict[str, list[Path]]) -> tuple[list[dict], list[dict], set[Path]]:
    summaries, failures, checked = [], [], set()
    for fmt in ("obj", "ply", "stl", "glb", "gltf"):
        for path in artifacts.get(fmt, []):
            if path.suffix.lower() not in {".obj", ".ply", ".stl", ".glb", ".gltf"}:
                continue  # the manifest also lists format-owned sidecars (MTL, BIN)
            try:
                summaries.append(validate_native_mesh(path, fmt))
                checked.add(path)
            except ValidationError as error:
                failures.append({"path": str(path), "error": str(error)})
    return summaries, failures, checked


def validate_sdf_bundles(root: Path, artifacts: dict[str, list[Path]]) -> tuple[list[dict], list[dict], set[Path]]:
    summaries, failures, checked = [], [], set()
    for sdf_file in artifacts.get("sdf", []):
        if sdf_file.name != "model.sdf":
            continue
        try:
            glb, sdf_summary = validate_sdf(root, sdf_file)
            _, mesh_summary = validate_mesh_geometry(glb, gltf_coordinates=True)
            mesh_summary["source"] = "SDF referenced GLB"
            summaries.extend((sdf_summary, mesh_summary))
            checked.add(glb)
        except ValidationError as error:
            failures.append({"path": str(sdf_file), "error": str(error)})
    return summaries, failures, checked


def validate_optional_usdz(path: Path) -> tuple[dict | None, list[dict]]:
    try:
        summary = validate_usdz(path.resolve())
    except ValidationError as error:
        return None, [{"path": str(path), "error": str(error)}]
    reference = summary.get("reference_composition", {})
    if reference.get("result") != "passed":
        return summary, [{"path": str(path), "error": reference.get("error", "USDZ reference composition failed")}]
    return summary, []


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifest_or_directory", type=Path, help="manifest.json or generation result directory")
    parser.add_argument("--usdz", type=Path, help="optional Blender-produced USDZ file to inspect with OpenUSD")
    args = parser.parse_args()

    root, manifest = read_manifest(args.manifest_or_directory)
    artifacts = artifact_paths(root, manifest)
    summaries, failures, checked = validate_native_meshes(artifacts)
    sdf_summaries, sdf_failures, sdf_checked = validate_sdf_bundles(root, artifacts)
    summaries += sdf_summaries
    failures += sdf_failures
    checked |= sdf_checked
    optional = None
    if args.usdz:
        optional, usdz_failures = validate_optional_usdz(args.usdz)
        failures += usdz_failures
    if not checked:
        failures.append({"path": str(root), "error": "no native mesh artifact was decoded"})
    if not summaries:
        failures.append({"path": str(root), "error": "manifest contains no supported mesh artifact to validate"})
    result = "failed" if failures else "passed"
    print(json.dumps({"result": result, "manifest": str(root / "manifest.json"), "native_artifacts": summaries, "usdz": optional, "failures": failures}, indent=2, sort_keys=True))
    return 1 if failures else 0

if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except ValidationError as error:
        print(json.dumps({"result": "failed", "error": str(error)}, sort_keys=True), file=sys.stderr)
        raise SystemExit(1)
