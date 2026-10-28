#!/usr/bin/env python3
"""Independently inspect polygonal cylinder and cone exports from a manifest."""
from __future__ import annotations

import argparse
import json
import math
import sys
import xml.etree.ElementTree as ET
from collections.abc import Callable
from pathlib import Path
from typing import Any

import numpy as np
import trimesh

if __package__:
    from .validate_assets import ValidationError, gltf_document, require
else:  # run as `python3 scripts/validate_primitives.py`
    from validate_assets import ValidationError, gltf_document, require

TOL = 3e-5
SHAPES = [
    {"name": "offset_cylinder", "kind": "cylinder", "radius": 1.25, "depth": 3.5, "segments": 12, "center": [-3.0, 0.0, 1.0], "color": [0.78, 0.32, 0.12, 1.0]},
    {"name": "offset_cone", "kind": "cone", "radius": 0.8, "depth": 2.4, "segments": 8, "center": [3.0, 0.0, -0.5], "color": [0.08, 0.62, 0.58, 1.0]},
]


def manifest_artifacts(path: Path) -> tuple[Path, dict[str, list[Path]]]:
    manifest_path = path / "manifest.json" if path.is_dir() else path
    try:
        manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise ValidationError(f"cannot read manifest {manifest_path}: {error}") from error
    require(isinstance(manifest, dict), f"manifest is not a JSON object: {manifest_path}")
    root = manifest_path.parent.resolve()
    grouped: dict[str, list[Path]] = {}
    for item in manifest.get("artifacts", []):
        require(isinstance(item, dict), "invalid artifact entry")
        fmt, rel = item.get("format"), item.get("path")
        require(isinstance(fmt, str) and isinstance(rel, str), "invalid artifact entry")
        candidate = (root / rel).resolve()
        require(candidate.is_relative_to(root) and candidate.is_file(), f"missing or escaping artifact: {rel}")
        grouped.setdefault(fmt, []).append(candidate)
    return root, grouped

def sdf_mesh(root: Path, path: Path) -> Path:
    try:
        tree = ET.parse(path)
    except (OSError, ET.ParseError) as error:
        raise ValidationError(f"cannot parse SDF {path}: {error}") from error
    uris = [node.text for node in tree.findall(".//uri") if node.text]
    require(len(uris) == 2 and len(set(uris)) == 1, f"{path}: expected matching visual/collision mesh URIs")
    rel = Path(uris[0])
    require(not rel.is_absolute() and ".." not in rel.parts, f"{path}: unsafe mesh URI")
    mesh = (path.parent / rel).resolve()
    require(mesh.is_relative_to(root) and mesh.is_file(), f"{path}: missing or escaping mesh {rel}")
    return mesh

def load_meshes(path: Path) -> list[tuple[str, trimesh.Trimesh]]:
    try:
        scene = trimesh.load(path, force="scene", process=False)
    except Exception as error:
        raise ValidationError(f"trimesh could not decode {path}: {error}") from error
    meshes = []
    for node in scene.graph.nodes_geometry:
        transform, geometry_name = scene.graph.get(node)
        mesh = scene.geometry[geometry_name].copy()
        mesh.apply_transform(transform)
        mesh.merge_vertices()
        meshes.append((str(node), mesh))
    require(meshes, f"{path}: no mesh geometry decoded")
    return meshes

def polygon_metrics(shape: dict) -> tuple[float, float]:
    n, r, h = shape["segments"], shape["radius"], shape["depth"]
    base_area = n * r * r * math.sin(2.0 * math.pi / n) / 2.0
    perimeter = 2.0 * n * r * math.sin(math.pi / n)
    if shape["kind"] == "cylinder":
        return base_area * h, perimeter * h + 2.0 * base_area
    apothem = r * math.cos(math.pi / n)
    slant = math.hypot(h, apothem)
    return base_area * h / 3.0, perimeter * slant / 2.0 + base_area

def check_component(path: Path, mesh: trimesh.Trimesh, shape: dict, gltf_axes: bool) -> dict:
    n = shape["segments"]
    expected_vertices = 2*n + 2 if shape["kind"] == "cylinder" else n + 2
    expected_faces = 4*n if shape["kind"] == "cylinder" else 2*n
    require(mesh.is_watertight, f"{path}: {shape['name']} is not watertight after welding coincident export vertices")
    require(len(mesh.vertices) == expected_vertices, f"{path}: {shape['name']} has {len(mesh.vertices)} welded vertices, expected {expected_vertices}")
    require(len(mesh.faces) == expected_faces, f"{path}: {shape['name']} has {len(mesh.faces)} triangles, expected {expected_faces}")
    low, high = mesh.bounds
    center = np.asarray(shape["center"], dtype=float)
    radius, depth = shape["radius"], shape["depth"]
    expected_low = center + [-radius, -radius, -depth/2]
    expected_high = center + [radius, radius, depth/2]
    if gltf_axes:
        # Native glTF uses [x, z, -y], which preserves orientation and these symmetric y bounds.
        expected_low, expected_high = np.array([expected_low[0], expected_low[2], -expected_high[1]]), np.array([expected_high[0], expected_high[2], -expected_low[1]])
    require(np.allclose(low, expected_low, atol=TOL) and np.allclose(high, expected_high, atol=TOL), f"{path}: {shape['name']} bounds {low.tolist()}..{high.tolist()} mismatch")
    volume, area = polygon_metrics(shape)
    actual_volume = float(mesh.volume)
    actual_area = float(mesh.area)
    require(math.isclose(actual_volume, volume, rel_tol=TOL, abs_tol=TOL), f"{path}: {shape['name']} signed volume {actual_volume} != polygonal {volume}")
    require(math.isclose(actual_area, area, rel_tol=TOL, abs_tol=TOL), f"{path}: {shape['name']} area {actual_area} != polygonal {area}")
    return {"name": shape["name"], "vertices_after_weld": len(mesh.vertices), "triangles": len(mesh.faces), "watertight": True, "signed_volume": actual_volume, "polygonal_volume": volume, "surface_area": actual_area, "polygonal_surface_area": area, "bounds_min": low.tolist(), "bounds_max": high.tolist()}

def validate_coverage(artifacts: dict[str, list[Path]]) -> None:
    expected = {
        "obj": {".obj", ".mtl"}, "ply": {".ply"}, "stl": {".stl"},
        "gltf": {".gltf", ".bin"}, "glb": {".glb"},
        "sdf": {"model.sdf", "model.config", "meshes/model.glb"},
    }
    for fmt, expected_names in expected.items():
        entries = artifacts.get(fmt, [])
        names = [path.suffix.lower() for path in entries]
        if fmt == "sdf":
            names = ["meshes/model.glb" if path.as_posix().endswith("meshes/model.glb") else path.name for path in entries]
        require(set(names) == expected_names and len(names) == len(expected_names), f"manifest {fmt} artifacts {names} != required {sorted(expected_names)}")
    require(set(artifacts) == set(expected), f"manifest formats {sorted(artifacts)} != required {sorted(expected)}")

def check_gltf_materials(path: Path) -> dict:
    return gltf_materials(gltf_document(path), str(path))

def objects(value: object, label: str) -> list[dict]:
    require(isinstance(value, list) and all(isinstance(item, dict) for item in value), f"{label} is not a list of JSON objects")
    return value

def gltf_materials(doc: dict, label: str = "glTF") -> dict:
    materials = objects(doc.get("materials", []), f"{label}: materials")
    nodes = objects(doc.get("nodes", []), f"{label}: nodes")
    meshes = objects(doc.get("meshes", []), f"{label}: meshes")
    by_name = {shape["name"]: shape for shape in SHAPES}
    found = {}
    for node in nodes:
        name = node.get("name")
        if name not in by_name:
            continue
        mesh_index = node.get("mesh")
        require(isinstance(mesh_index, int) and 0 <= mesh_index < len(meshes), f"{label}: {name} has invalid mesh binding")
        primitives = objects(meshes[mesh_index].get("primitives", []), f"{label}: {name} primitives")
        require(len(primitives) == 1, f"{label}: {name} expected one primitive material binding")
        material_index = primitives[0].get("material")
        require(isinstance(material_index, int) and 0 <= material_index < len(materials), f"{label}: {name} has invalid material binding")
        pbr = materials[material_index].get("pbrMetallicRoughness", {})
        require(isinstance(pbr, dict), f"{label}: {name} pbrMetallicRoughness is not a JSON object")
        factor = pbr.get("baseColorFactor")
        numeric = isinstance(factor, list) and len(factor) == 4 and all(isinstance(value, (int, float)) and not isinstance(value, bool) for value in factor)
        require(numeric and np.allclose(factor, by_name[name]["color"], atol=0.003), f"{label}: {name} PBR color {factor} != {by_name[name]['color']}")
        found[name] = factor
    require(set(found) == set(by_name), f"{label}: missing named primitive material bindings: {sorted(set(by_name) - set(found))}")
    return {"pbr_materials_by_primitive": found}

def scoped_values(lines: list[str], scope: str, key: str, count: int, convert: Callable[[list[str]], Any]) -> dict[str, Any]:
    """Map each `scope NAME` line to `convert` of the values on its last `key` line with exactly `count` values.

    Lines with other field counts, and `key` lines before the first scope, are ignored.
    """
    values: dict[str, Any] = {}
    name = None
    for line in lines:
        fields = line.split()
        if fields[:1] == [scope] and len(fields) == 2:
            name = fields[1]
        elif fields[:1] == [key] and len(fields) == count + 1 and name is not None:
            values[name] = convert(fields[1:])
    return values

def utf8_text(path: Path) -> str:
    try:
        return path.read_bytes().decode("utf-8")
    except UnicodeDecodeError as error:
        raise ValidationError(f"{path}: not UTF-8: {error}") from error

def kd_color(values: list[str]) -> list[float]:
    try:
        return [float(value) for value in values]
    except ValueError as error:
        raise ValidationError(f"invalid Kd value {' '.join(values)!r}: {error}") from error

def obj_materials(obj_path: Path, mtl_text: str) -> dict:
    material_colors = scoped_values(mtl_text.splitlines(), "newmtl", "Kd", 3, kd_color)
    object_materials = scoped_values(utf8_text(obj_path).splitlines(), "o", "usemtl", 1, lambda values: values[0])
    expected = {shape["name"]: shape for shape in SHAPES}
    require(set(object_materials) == set(expected), f"{obj_path}: object material bindings {sorted(object_materials)} != {sorted(expected)}")
    for name, shape in expected.items():
        material = object_materials[name]
        color = material_colors.get(material)
        require(color is not None and np.allclose(color, shape["color"][:3], atol=TOL), f"{obj_path}: {name} diffuse color {color} != {shape['color'][:3]}")
    return {"diffuse_materials_by_primitive": {name: material_colors[object_materials[name]] for name in expected}}

def validate_file(path: Path, sdf_root: Path | None = None) -> dict:
    actual = sdf_mesh(sdf_root, path) if sdf_root is not None else path
    gltf_axes = actual.suffix in {".gltf", ".glb"}
    meshes = load_meshes(actual)
    # Welding can leave disconnected objects in one decoded mesh, so split by face connectivity.
    components = []
    for _, mesh in meshes:
        components.extend(mesh.split(only_watertight=False, repair=False))
    require(len(components) == 2, f"{actual}: expected two disconnected primitive components, got {len(components)}")
    expected = sorted(SHAPES, key=lambda item: item["center"][0])
    ordered = sorted(components, key=lambda mesh: float(mesh.bounds[0][0]))
    records = [check_component(actual, mesh, shape, gltf_axes) for mesh, shape in zip(ordered, expected)]
    summary = {"path": str(path), "decoded_mesh": str(actual), "components": records}
    if gltf_axes:
        summary.update(check_gltf_materials(actual))
    elif path.suffix == ".obj":
        mtl = path.with_suffix(".mtl")
        summary.update(obj_materials(path, utf8_text(mtl)))
    return summary

def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifest_or_directory", type=Path, help="manifest.json or generation result directory")
    args = parser.parse_args()
    root, artifacts = manifest_artifacts(args.manifest_or_directory)
    validate_coverage(artifacts)
    paths = []
    for fmt in ("obj", "ply", "stl", "gltf", "glb"):
        primary = next(path for path in artifacts[fmt] if path.suffix.lower() in {".obj", ".ply", ".stl", ".gltf", ".glb"})
        paths.append((primary, None))
    paths.append((next(path for path in artifacts["sdf"] if path.name == "model.sdf"), root))
    failures, reports = [], []
    for path, sdf_root in paths:
        try:
            reports.append(validate_file(path, sdf_root))
        except (ValidationError, OSError) as error:
            failures.append({"path": str(path), "error": str(error)})
    require(paths, "manifest has no supported primitive mesh artifacts")
    result = {"result": "failed" if failures else "passed", "manifest": str(root / "manifest.json"), "reports": reports, "failures": failures,
              "limits": "metrics use the decoded polygonal meshes; STL duplicates vertices and is welded by trimesh before topology checks; PLY/STL do not preserve materials; no smooth-cylinder/cone approximation or downstream consumer runtime is tested"}
    print(json.dumps(result, indent=2, sort_keys=True))
    return 1 if failures else 0

if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except ValidationError as error:
        print(json.dumps({"result": "failed", "error": str(error)}, sort_keys=True), file=sys.stderr)
        raise SystemExit(1)
