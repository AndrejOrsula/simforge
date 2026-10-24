"""Build the simforge-foundry 0.3.1 asset catalog pack in `catalogs/foundry/`.

The pack replaces the legacy `simforge_foundry` Python package for the Blender backend: node-group
blends converted from the foundry's CC0 node scripts, `provenance.json`, the foundry license, and
an asset catalog (`catalog.json`) whose recipes rebuild every foundry model and geometry with the
legacy defaults. Three stages, each run where its interpreter lives:

1. `author` runs the foundry node scripts and writes node-group-only blends. The scripts use
   Blender 4.x node APIs, so this stage runs inside Blender 4.5.8:

       blender --background --factory-startup --python-exit-code 1 \
           --python scripts/build_foundry_catalog.py -- author SITE_DIR STAGE_DIR

   SITE_DIR holds the installed `simforge_foundry/` package and its
   `simforge_foundry-<version>.dist-info/`; every script must match its RECORD hash.
2. `resave` appends each main group with the pinned Blender 5.2.2 `bpy` module, restores three
   Blender 4.5 Geometry Nodes behaviors that 5.x changed without versioning older files
   (integer Random Value, Subdivision Surface refinement and tiny Transform Geometry
   rotations, see `legacy_integer_random`, `legacy_subdivision_quality` and
   `legacy_transform_rotation`), and writes the compressed pack blends, `provenance.json` and
   the license:

       python3 scripts/build_foundry_catalog.py resave STAGE_DIR catalogs/foundry

3. `catalog` writes `catalog.json` from `provenance.json`, pinning every blend by BLAKE3 through
   the SimForge CLI, then validates the result with `simforge catalog list`. `--check` fails on
   drift instead of writing:

       python3 scripts/build_foundry_catalog.py catalog catalogs/foundry --simforge PATH [--check]

Recipe values follow the legacy pydantic model defaults, which differ from several node-group
socket defaults. Texture bake maps, samples and margins follow the legacy `BlModel` baker, and
`unbaked_links` is `use_default` because the legacy baker never rejects unbaked shader links.
"""

from __future__ import annotations

import argparse
import base64
import csv
import hashlib
import json
import math
import shutil
import subprocess
import sys
from pathlib import Path

CATALOG_NAME = "simforge-foundry"
LICENSE_NAME = "LICENSE-CC0"
SOURCE_DISTRIBUTION = "simforge_foundry"
SOURCE_VERSION = "0.3.1"
BLENDER_VERSIONS = {"author": (4, 5, 8), "resave": (5, 2, 2)}

# (pack path below blends/, foundry node script, main node group)
BLENDS = [
    ("geometry/asteroid.blend", "geometry/object/asteroid/nodes.py", "Asteroid"),
    ("geometry/bag.blend", "geometry/object/bag/nodes.py", "random_bag"),
    ("geometry/cubesat.blend", "geometry/object/cubesat/nodes.py", "Cubesat"),
    ("geometry/hole.blend", "geometry/object/peg_in_hole/nodes_hole.py", "Hole"),
    ("geometry/module.blend", "geometry/object/peg_in_hole/nodes_module.py", "Module"),
    ("geometry/peg.blend", "geometry/object/peg_in_hole/nodes_peg.py", "Peg"),
    ("geometry/rock.blend", "geometry/object/rock/nodes.py", "Rock"),
    ("geometry/scoop.blend", "geometry/object/scoop/nodes.py", "random_scoop"),
    ("geometry/solar_panel.blend", "geometry/object/solar_panel/nodes.py", "SolarPanel"),
    ("geometry/mars_surface.blend", "geometry/terrain/mars_surface/nodes.py", "MarsSurface"),
    ("geometry/moon_surface.blend", "geometry/terrain/moon_surface/nodes.py", "MoonSurface"),
    ("material/random.blend", "material/random/nodes.py", "random_material"),
    ("material/brushed_chrome.blend", "material/metal/brushed_chrome/nodes.py", "BrushedChrome"),
    ("material/scratched_metal.blend", "material/metal/scratched_metal/nodes.py", "ScratchedMetalShader"),
    ("material/smooth_gold.blend", "material/metal/smooth_gold/nodes.py", "GoldSmoothShader"),
    ("material/smooth_metal.blend", "material/metal/smooth_metal/nodes.py", "Smooth Metal"),
    ("material/asteroid.blend", "material/natural/asteroid/nodes.py", "AsteroidShader"),
    ("material/mars_rock.blend", "material/natural/mars_rock/nodes.py", "MarsRockShader"),
    ("material/mars_surface.blend", "material/natural/mars_surface/nodes.py", "MarsSurfaceShader"),
    ("material/moon_rock.blend", "material/natural/moon_rock/nodes.py", "MoonRockShader"),
    ("material/moon_surface.blend", "material/natural/moon_surface/nodes.py", "MoonSurfaceShader"),
    ("material/scratched_plastic.blend", "material/plastic/scratched_plastic/nodes.py", "ScratchedPlasticShader"),
    ("material/solar_cell.blend", "material/tech/solar_cell/nodes.py", "SolarCellShader"),
    ("material/solar_panel.blend", "material/tech/solar_panel/nodes.py", "SolarPanelShader"),
]
GROUP_BLEND = {group: blend for blend, _, group in BLENDS}


def arguments() -> list[str]:
    return sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else sys.argv[1:]


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write_json(path: Path, value) -> None:
    path.write_text(json.dumps(value, indent=2) + "\n", encoding="utf-8")


# Stage 1: author (Blender 4.5.8).


def check_distribution(fields: dict[str, str]) -> None:
    """Fail unless METADATA identifies the pinned source distribution."""
    for key, expected in (("Name", SOURCE_DISTRIBUTION), ("Version", SOURCE_VERSION)):
        actual = fields.get(key)
        if actual != expected:
            raise SystemExit(f"source distribution {key} must be {expected!r}, got {actual!r}")


def check_blender_version(stage: str, version: tuple[int, int, int]) -> None:
    """Fail unless the runtime matches the stage's pinned Blender version."""
    expected = BLENDER_VERSIONS[stage]
    if version != expected:
        raise SystemExit(f"{stage} requires Blender {expected}, got {version}")


def check_record(site_dir: Path, dist_info: Path) -> None:
    """Fail unless every node script `BLENDS` runs matches the distribution's RECORD hash."""
    with (dist_info / "RECORD").open(encoding="utf-8", newline="") as record:
        hashes = {row[0]: row[1] for row in csv.reader(record) if len(row) >= 2}
    for _, script, _ in BLENDS:
        member = f"simforge_foundry/{script}"
        expected = hashes.get(member, "")
        if not expected.startswith("sha256="):
            raise SystemExit(f"RECORD has no sha256 for {member}")
        digest = hashlib.sha256((site_dir / member).read_bytes()).digest()
        actual = "sha256=" + base64.urlsafe_b64encode(digest).rstrip(b"=").decode()
        if actual != expected:
            raise SystemExit(f"{member} does not match its RECORD hash")


def author(site_dir: Path, stage_dir: Path) -> None:
    import bpy

    check_blender_version("author", bpy.app.version)
    foundry = site_dir / "simforge_foundry"
    dist_infos = sorted(site_dir.glob("simforge_foundry-*.dist-info"))
    if len(dist_infos) != 1 or not foundry.is_dir():
        raise SystemExit(f"{site_dir} must hold simforge_foundry/ and exactly one dist-info")
    metadata = (dist_infos[0] / "METADATA").read_text(encoding="utf-8").splitlines()
    fields = dict(line.split(": ", 1) for line in metadata if ": " in line and not line.startswith(" "))
    check_distribution(fields)
    licenses = [path for path in dist_infos[0].rglob(LICENSE_NAME) if path.is_file()]
    if len(licenses) != 1:
        raise SystemExit(f"expected one {LICENSE_NAME} in {dist_infos[0]}")
    check_record(site_dir, dist_infos[0])
    stage_dir.mkdir(parents=True, exist_ok=False)
    shutil.copyfile(licenses[0], stage_dir / LICENSE_NAME)
    records = []
    for blend, script, group in BLENDS:
        bpy.ops.wm.read_factory_settings(use_empty=True)
        before = set(bpy.data.node_groups.keys())
        bpy.ops.script.python_file_run(filepath=str(foundry / script))
        created = {item for item in bpy.data.node_groups if item.name not in before}
        if group not in {item.name for item in created}:
            raise SystemExit(f"{script} did not create node group {group!r}")
        output = stage_dir / "blends" / blend
        output.parent.mkdir(parents=True, exist_ok=True)
        bpy.data.libraries.write(str(output), created, fake_user=True, compress=False)
        records.append(
            {
                "blend": blend,
                "script": script,
                "script_sha256": sha256(foundry / script),
                "group": group,
                "groups": sorted(item.name for item in created),
            }
        )
        print(f"authored {blend} from {script}", flush=True)
    write_json(
        stage_dir / "author.json",
        {
            "distribution": fields["Name"],
            "version": fields["Version"],
            "license": fields["License"],
            "metadata_sha256": sha256(dist_infos[0] / "METADATA"),
            "record_sha256": sha256(dist_infos[0] / "RECORD"),
            "blender": bpy.app.version_string,
            "blends": records,
        },
    )


# Stage 2: resave (pinned bpy 5.2.2).


def interface(group) -> list[dict]:
    return [
        {"name": item.name, "identifier": item.identifier, "socket_type": item.socket_type}
        for item in group.interface.items_tree.values()
        if item.item_type == "SOCKET" and item.in_out == "INPUT"
    ]


def enabled_input(node, name: str):
    found = [socket for socket in node.inputs if socket.enabled and socket.name == name]
    if len(found) != 1:
        raise SystemExit(f"{node.id_data.name}/{node.name}: expected one enabled input {name!r}")
    return found[0]


def feed(tree, source, target) -> None:
    """Give `target` what the input `source` receives: its link source or its default value."""
    if source.is_linked:
        tree.links.new(source.links[0].from_socket, target)
    else:
        target.default_value = source.default_value


def legacy_integer_random(tree) -> int:
    """Rebuild each integer Random Value node with Blender 4.5's formula; return the count.

    Blender 4.5 returned floor(hash_to_float(ID, Seed) * (Max + 1 - Min) + Min) in float32;
    Blender 5.x returns Min + hash(ID, Seed) % (Max - Min + 1) (upstream commit 513c0494ba4),
    which draws other integers for the same ID and seed. A float Random Value returns
    hash_to_float(Seed, ID) * (Max - Min) + Min in both, so one with Min 0, Max 1 and ID and
    Seed swapped yields 4.5's hash. Integer Math nodes take Min and Max so implicit float to
    integer conversions match the original integer sockets.
    """
    nodes, links = tree.nodes, tree.links
    count = 0
    for node in list(nodes):
        if node.bl_idname != "FunctionNodeRandomValue" or node.data_type != "INT":
            continue
        outputs = [socket for socket in node.outputs if socket.enabled and socket.name == "Value"]
        unit = nodes.new("FunctionNodeRandomValue")
        unit.data_type = "FLOAT"
        enabled_input(unit, "Min").default_value = 0.0
        enabled_input(unit, "Max").default_value = 1.0
        seed = enabled_input(node, "Seed")
        if seed.is_linked:
            feed(tree, seed, enabled_input(unit, "ID"))
        else:
            # ID is an implicit field input that ignores its default value; link a constant.
            constant = nodes.new("FunctionNodeInputInt")
            constant.integer = seed.default_value
            links.new(constant.outputs[0], enabled_input(unit, "ID"))
        identifier = enabled_input(node, "ID")
        if identifier.is_linked:
            feed(tree, identifier, enabled_input(unit, "Seed"))
        else:
            links.new(nodes.new("GeometryNodeInputID").outputs[0], enabled_input(unit, "Seed"))
        low = nodes.new("FunctionNodeIntegerMath")
        low.operation = "ADD"
        feed(tree, enabled_input(node, "Min"), low.inputs[0])
        low.inputs[1].default_value = 0
        high = nodes.new("FunctionNodeIntegerMath")
        high.operation = "ADD"
        feed(tree, enabled_input(node, "Max"), high.inputs[0])
        high.inputs[1].default_value = 1
        span = nodes.new("FunctionNodeIntegerMath")
        span.operation = "SUBTRACT"
        links.new(high.outputs[0], span.inputs[0])
        links.new(low.outputs[0], span.inputs[1])
        scale = nodes.new("ShaderNodeMath")
        scale.operation = "MULTIPLY"
        links.new(next(s for s in unit.outputs if s.enabled and s.name == "Value"), scale.inputs[0])
        links.new(span.outputs[0], scale.inputs[1])
        offset = nodes.new("ShaderNodeMath")
        offset.operation = "ADD"
        links.new(scale.outputs[0], offset.inputs[0])
        links.new(low.outputs[0], offset.inputs[1])
        result = nodes.new("FunctionNodeFloatToInt")
        result.rounding_mode = "FLOOR"
        links.new(offset.outputs[0], result.inputs[0])
        for socket in outputs:
            for link in list(socket.links):
                links.new(result.outputs[0], link.to_socket)
        nodes.remove(node)
        count += 1
    return count


def legacy_subdivision_quality(tree) -> int:
    """Feed each Subdivision Surface node's Level into its Quality input; return the count.

    Blender 4.5 refined the limit surface to Level. Blender 5.2 added a Quality input
    (default 3, clamped to 1-10) that takes Level's place when Limit Surface is on (upstream
    commit d9cf1963537), without versioning older files, so a level other than 3 moved
    vertices. Equal to 4.5 for levels up to 10.
    """
    count = 0
    for node in tree.nodes:
        if node.bl_idname != "GeometryNodeSubdivisionSurface":
            continue
        feed(tree, enabled_input(node, "Level"), enabled_input(node, "Quality"))
        count += 1
    return count


def legacy_transform_rotation(tree) -> int:
    """Skip tiny rotations in Transform Geometry nodes as Blender 4.5 did; return the count.

    Blender 4.5 only translated when 2 * acos(W) of the rotation quaternion was at most 1e-7
    and the scale was 1 within 1e-9, which in float32 skipped rotations below about 0.04
    degrees. Blender 5.x tests the quaternion's imaginary part instead (upstream commit
    a6082d7b3f2) and applies them. Each component-mode node with a rotation that is linked
    or nonzero receives the identity rotation exactly when 4.5 would have ignored its own.
    """
    nodes, links = tree.nodes, tree.links
    count = 0
    for node in list(nodes):
        if node.bl_idname != "GeometryNodeTransform":
            continue
        # 5.x turned the mode property into a menu input; its value reads "Components".
        modes = [socket for socket in node.inputs if socket.name == "Mode"]
        if modes and (modes[0].is_linked or str(modes[0].default_value).upper() != "COMPONENTS"):
            continue
        rotation = enabled_input(node, "Rotation")
        if not rotation.is_linked and not any(rotation.default_value):
            continue
        quaternion = nodes.new("FunctionNodeRotationToQuaternion")
        feed(tree, rotation, quaternion.inputs[0])
        arc = nodes.new("ShaderNodeMath")
        arc.operation = "ARCCOSINE"
        links.new(next(s for s in quaternion.outputs if s.name == "W"), arc.inputs[0])
        angle = nodes.new("ShaderNodeMath")
        angle.operation = "MULTIPLY"
        links.new(arc.outputs[0], angle.inputs[0])
        angle.inputs[1].default_value = 2.0
        turns = nodes.new("FunctionNodeCompare")
        turns.data_type = "FLOAT"
        turns.operation = "GREATER_THAN"
        links.new(angle.outputs[0], enabled_input(turns, "A"))
        enabled_input(turns, "B").default_value = 1e-7
        scales = nodes.new("FunctionNodeCompare")
        scales.data_type = "VECTOR"
        scales.mode = "ELEMENT"
        scales.operation = "NOT_EQUAL"
        feed(tree, enabled_input(node, "Scale"), enabled_input(scales, "A"))
        enabled_input(scales, "B").default_value = (1.0, 1.0, 1.0)
        enabled_input(scales, "Epsilon").default_value = 1e-9
        keep = nodes.new("FunctionNodeBooleanMath")
        keep.operation = "OR"
        links.new(turns.outputs[0], keep.inputs[0])
        links.new(scales.outputs[0], keep.inputs[1])
        switch = nodes.new("GeometryNodeSwitch")
        switch.input_type = "ROTATION"
        links.new(keep.outputs[0], enabled_input(switch, "Switch"))
        feed(tree, rotation, enabled_input(switch, "True"))
        links.new(switch.outputs[0], rotation)
        count += 1
    return count


def resave(stage_dir: Path, pack_dir: Path) -> None:
    import bpy

    check_blender_version("resave", bpy.app.version)
    record = json.loads((stage_dir / "author.json").read_text(encoding="utf-8"))
    if [(item["blend"], item["group"]) for item in record["blends"]] != [(b, g) for b, _, g in BLENDS]:
        raise SystemExit("author.json does not match this builder's blend list")
    blends = []
    for item in record["blends"]:
        bpy.ops.wm.read_factory_settings(use_empty=True)
        source = stage_dir / "blends" / item["blend"]
        with bpy.data.libraries.load(str(source), link=False) as (data_from, data_to):
            if item["group"] not in data_from.node_groups:
                raise SystemExit(f"{item['group']!r} missing from {source}")
            data_to.node_groups = [item["group"]]
        group = bpy.data.node_groups[item["group"]]
        geometry_trees = [tree for tree in bpy.data.node_groups if tree.bl_idname == "GeometryNodeTree"]
        legacy = {
            "integer_random_value": sum(legacy_integer_random(tree) for tree in geometry_trees),
            "subdivision_quality": sum(legacy_subdivision_quality(tree) for tree in geometry_trees),
            "transform_rotation": sum(legacy_transform_rotation(tree) for tree in geometry_trees),
        }
        output = pack_dir / "blends" / item["blend"]
        output.parent.mkdir(parents=True, exist_ok=True)
        bpy.data.libraries.write(str(output), set(bpy.data.node_groups), fake_user=True, compress=True)
        blends.append(
            {
                **item,
                "groups": sorted(node_group.name for node_group in bpy.data.node_groups),
                "tree_type": group.bl_idname,
                "inputs": interface(group),
                "legacy_behavior_nodes": legacy,
            }
        )
        print(f"resaved {item['blend']}", flush=True)
    shutil.copyfile(stage_dir / LICENSE_NAME, pack_dir / LICENSE_NAME)
    write_json(
        pack_dir / "provenance.json",
        {
            "schema_version": 1,
            "source": {
                key: record[key]
                for key in ("distribution", "version", "license", "metadata_sha256", "record_sha256")
            },
            "author_blender": record["blender"],
            "resave_blender": bpy.app.version_string,
            "builder": "scripts/build_foundry_catalog.py",
            "blends": blends,
        },
    )


# Stage 3: catalog (host).

SEED = {"kind": "request_seed"}
BAKE_SAMPLES = {"base_color": 3, "normal": 4, "roughness": 2, "metallic": 1, "emission": 1}
POSITIVE = {"exclusive_minimum": 0.0}
NON_NEGATIVE = {"minimum": 0.0}
POSITIVE_INTEGER = {"minimum": 1}
INPUT_KINDS = {"boolean": "boolean", "integer": "integer", "number": "float", "vector3": "vector"}


def field(name, kind, default, bounds=None, description=None):
    return (name, kind, default, bounds or {}, description)


def gn(resource, group, fields=(), fixed=None, seed_socket=None):
    """A Geometry Nodes modifier whose `fields` become catalog parameters of the same name."""
    inputs = dict(fixed or {})
    if seed_socket:
        inputs[seed_socket] = SEED
    for name, kind, *_ in fields:
        inputs[name] = {"kind": INPUT_KINDS[kind], "value": {"$param": name}}
    return {"kind": "geometry_nodes", "resource": resource, "group": group, "inputs": inputs}, list(fields)


def number(value):
    return {"kind": "float", "value": value}


def color(value):
    return {"kind": "color", "value": list(value)}


def shader(group, inputs=None):
    return {"kind": "shader_group", "resource": group_resource(group), "group": group, "inputs": inputs or {}}


def group_resource(group):
    return Path(GROUP_BLEND[group]).with_suffix("").as_posix().replace("/", "_")


# Legacy shader field values (simforge_foundry.material.*), applied to every listed input.
MOON_ROCK_SHADER = {
    "scale": number(16.0),
    "color1": color((0.25, 0.25, 0.25, 1.0)),
    "color2": color((0.01, 0.01, 0.01, 1.0)),
    "edge_color": color((0.4, 0.4, 0.4, 1.0)),
    "noise_scale": number(7.0),
    "noise_detail": number(15.0),
    "noise_roughness": number(0.25),
    "light_noise_scale": number(5.0),
    "light_noise_roughness": number(0.8),
    "roughness": number(1.0),
    "noise_bump_scale": number(15.0),
    "noise_bump_strength": number(0.05),
    "detailed_noise_bump_strength": number(0.25),
    "edge_color_strength": number(0.75),
    "noise_scale_mixer": number(0.01),
    "noise_bump_roughness": number(1.0),
    "voronoi_bump_scale": number(2.0),
    "voronoi_bump_strength": number(0.75),
}
ASTEROID_SHADER = {
    "scale": number(1.0),
    "color1": color((0.1, 0.1, 0.1, 1.0)),
    "color2": color((0.02, 0.02, 0.02, 1.0)),
}
SOLAR_CELL_SHADER = {
    "scale": number(1.0),
    "color1": color((1.0, 0.35, 0.065, 1.0)),
    "color2": color((0.02, 0.02, 0.02, 1.0)),
    "grid_visibility": number(0.3),
    "roughness": number(1.0),
    "bump_strength": number(0.2),
}
SOLAR_PANEL_SHADER = {
    "color1": color((0.0, 0.015, 0.175, 1.0)),
    "color2": color((0.0, 0.005, 0.125, 1.0)),
}
SOLAR_PANEL_DARK_SHADER = {
    "color1": color((0.15, 0.15, 0.15, 1.0)),
    "color2": color((0.05, 0.05, 0.05, 1.0)),
}
MATERIALS = {
    "asteroid": shader("AsteroidShader", ASTEROID_SHADER),
    "brushed_chrome": shader("BrushedChrome"),
    "mars_rock": shader("MarsRockShader"),
    "moon_rock": shader("MoonRockShader", MOON_ROCK_SHADER),
    "scratched_metal": shader("ScratchedMetalShader"),
    "scratched_plastic": shader("ScratchedPlasticShader"),
    "smooth_gold": shader("GoldSmoothShader"),
    "smooth_metal": shader("Smooth Metal"),
    "solar_cell": shader("SolarCellShader", SOLAR_CELL_SHADER),
    "solar_panel": shader("SolarPanelShader", SOLAR_PANEL_SHADER),
    "solar_panel_dark": shader("SolarPanelShader", SOLAR_PANEL_DARK_SHADER),
}


def named(key):
    return {"kind": "named_material", "value": key}


def random_material(keys):
    fixed = {"mat_count": {"kind": "integer", "value": len(keys)}}
    fixed.update({f"mat{index}": named(key) for index, key in enumerate(keys)})
    return gn(group_resource("random_material"), "random_material", fixed=fixed, seed_socket="seed")


ROCK = gn(
    group_resource("Rock"),
    "Rock",
    [
        field("detail", "integer", 4, POSITIVE_INTEGER, "Subdivision detail level"),
        field("scale", "vector3", [0.08, 0.08, 0.04], POSITIVE, "Mean rock dimensions in meters"),
        field("scale_std", "vector3", [0.008, 0.008, 0.004], NON_NEGATIVE, "Dimension standard deviation"),
        field("horizontal_cut_enable", "boolean", False, None, "Cut the rock with a horizontal plane"),
        field("horizontal_cut_offset", "number", 0.0, None, "Vertical offset of the horizontal cut"),
    ],
    seed_socket="seed",
)
ASTEROID = gn(
    group_resource("Asteroid"),
    "Asteroid",
    [
        field("detail", "integer", 4, POSITIVE_INTEGER, "Subdivision detail level"),
        field("scale", "vector3", [0.1, 0.1, 0.1], POSITIVE, "Mean asteroid dimensions in meters"),
        field("scale_std", "vector3", [0.01, 0.01, 0.01], NON_NEGATIVE, "Dimension standard deviation"),
    ],
    seed_socket="seed",
)


def surface(group):
    return gn(
        group_resource(group),
        group,
        [
            field("scale", "vector3", [5.0, 5.0, 0.5], POSITIVE, "Terrain extent and height in meters"),
            field("density", "number", 0.1, POSITIVE, "Rock and crater density"),
            field("flat_area_size", "number", 0.0, NON_NEGATIVE, "Side length of the central flat area"),
            field("rock_mesh_boolean_enable", "boolean", False, None, "Union scattered rocks into the mesh"),
        ],
        seed_socket="seed",
    )


CUBESAT = gn(
    group_resource("Cubesat"),
    "Cubesat",
    [
        field("rail_size", "number", 0.005, POSITIVE, "Rail cross-section size"),
        field("rail_end_length", "number", 0.01, NON_NEGATIVE, "Rail end extension length"),
        field("border_size", "number", 0.002, POSITIVE, "Panel border size"),
    ],
    fixed={
        "cells_mat1": named("solar_panel"),
        "cells_mat2": named("solar_panel_dark"),
        "cells_mat3": named("solar_cell"),
        "frame_mat1": named("smooth_gold"),
        "frame_mat2": named("scratched_metal"),
        "frame_mat3": named("scratched_plastic"),
        "frame_mat4": named("brushed_chrome"),
    },
    seed_socket="seed",
)
CUBESAT_MATERIALS = [
    "solar_panel",
    "solar_panel_dark",
    "solar_cell",
    "smooth_gold",
    "scratched_metal",
    "scratched_plastic",
    "brushed_chrome",
]
BAG = gn(
    group_resource("random_bag"),
    "random_bag",
    [
        field("detail", "integer", 3, POSITIVE_INTEGER, "Subdivision detail level"),
        field("scale", "vector3", [0.35, 0.2, 0.075], None, "Bag dimensions in meters"),
    ],
    seed_socket="seed",
)
BAG_MATERIALS = ["moon_rock", "mars_rock"]
SCOOP = gn(
    group_resource("random_scoop"),
    "random_scoop",
    [
        field("subdivisions", "integer", 3, POSITIVE_INTEGER, "Scoop subdivision level"),
        field("tooth_subdivisions_offset", "integer", -1, None, "Tooth subdivision offset"),
        field("mount_radius", "number", 0.025, POSITIVE, "Mount radius in meters"),
        field("mount_vertices_ratio", "number", 0.75, POSITIVE, "Mount vertex ratio"),
    ],
    seed_socket="seed",
)
SCOOP_MATERIALS = [
    "smooth_metal",
    "scratched_metal",
    "brushed_chrome",
    "smooth_gold",
    "scratched_plastic",
    "moon_rock",
    "mars_rock",
    "asteroid",
]
MODULE = gn(
    group_resource("Module"),
    "Module",
    [
        field("module_centering", "boolean", True, None, "Center the module at the origin"),
        field("module_size", "number", 0.15, POSITIVE, "Module side length"),
        field("module_thickness", "number", 0.2, POSITIVE, "Module thickness"),
        field("module_size_tolerance", "number", 0.0, NON_NEGATIVE, "Module size tolerance"),
        field("module_count_x", "integer", 1, POSITIVE_INTEGER, "Module count along X"),
        field("module_count_y", "integer", 1, POSITIVE_INTEGER, "Module count along Y"),
        field("holes_enable", "boolean", False, None, "Add mounting holes"),
        field("holes_vertices", "integer", 16, POSITIVE_INTEGER, "Mounting hole vertex count"),
        field("holes_offset_from_corner", "number", 0.015, POSITIVE, "Mounting hole corner offset"),
        field("holes_diameter", "number", 0.0043, POSITIVE, "Mounting hole diameter"),
    ],
)
HOLE = gn(
    group_resource("Hole"),
    "Hole",
    [
        field("hole_position_offset_min", "vector3", [-0.05, -0.05, -0.05], None, "Minimum hole position offset"),
        field("hole_position_offset_max", "vector3", [0.05, 0.05, 0.05], None, "Maximum hole position offset"),
        field(
            "hole_orientation_offset_min",
            "vector3",
            [-20.0 / 180.0 * math.pi, -20.0 / 180.0 * math.pi, -math.pi],
            None,
            "Minimum hole orientation offset in radians",
        ),
        field(
            "hole_orientation_offset_max",
            "vector3",
            [20.0 / 180.0 * math.pi, 20.0 / 180.0 * math.pi, math.pi],
            None,
            "Maximum hole orientation offset in radians",
        ),
        field("hole_insertion_angle_min", "number", 0.0, None, "Minimum insertion angle in radians"),
        field("hole_insertion_angle_max", "number", 2.0 * math.pi, None, "Maximum insertion angle in radians"),
        field("hole_depth_factor_min", "number", 0.25, POSITIVE, "Minimum hole depth factor"),
        field("hole_depth_factor_max", "number", 0.75, POSITIVE, "Maximum hole depth factor"),
        field("hole_size_tolerance", "number", 0.001, POSITIVE, "Hole size tolerance"),
        field("wall_enable", "boolean", True, None, "Add a wall around the hole"),
        field("wall_remove_inner_holes", "boolean", False, None, "Remove inner holes from the wall"),
        field("wall_thickness", "number", 0.005, POSITIVE, "Wall thickness"),
        field("wall_include_bottom", "boolean", True, None, "Close the hole bottom"),
    ],
    seed_socket="random_seed",
)
PEG = gn(
    group_resource("Peg"),
    "Peg",
    [
        field("profile_p_circle", "number", 0.333, POSITIVE, "Probability of a circular profile"),
        field("profile_n_vertices_circle", "integer", 48, POSITIVE_INTEGER, "Circular profile vertex count"),
        field("profile_n_vertices_ngon_min", "integer", 3, POSITIVE_INTEGER, "Minimum polygon profile vertex count"),
        field("profile_n_vertices_ngon_max", "integer", 12, POSITIVE_INTEGER, "Maximum polygon profile vertex count"),
        field("radius_min", "number", 0.01, POSITIVE, "Minimum radius"),
        field("radius_max", "number", 0.025, POSITIVE, "Maximum radius"),
        field("height_min", "number", 0.04, POSITIVE, "Minimum height"),
        field("height_max", "number", 0.08, POSITIVE, "Maximum height"),
        field("aspect_ratio_min", "number", 0.25, POSITIVE, "Minimum aspect ratio"),
        field("aspect_ratio_max", "number", 1.0, POSITIVE, "Maximum aspect ratio"),
        field("taper_factor_min", "number", 0.0, NON_NEGATIVE, "Minimum taper factor"),
        field("taper_factor_max", "number", 0.0, NON_NEGATIVE, "Maximum taper factor"),
        field("use_uniform_geometry", "boolean", False, None, "Use uniform geometry"),
    ],
    seed_socket="random_seed",
)
SOLAR_PANEL = gn(
    group_resource("SolarPanel"),
    "SolarPanel",
    [
        field("scale", "vector3", [1.0, 1.0, 0.05], POSITIVE, "Panel dimensions in meters"),
        field("border_size", "number", 0.0, NON_NEGATIVE, "Frame border size"),
        field("panel_depth", "number", 0.0, NON_NEGATIVE, "Cell panel depth"),
    ],
    seed_socket="seed",
)
TRIANGULATE = ({"kind": "triangulate"}, [])

# (asset id, kind, description, randomizable, tags, modifiers, object material, named materials,
#  legacy texture resolutions or None for geometry-only assets)
ASSETS = [
    ("asteroid", "model", "Asteroid with a baked asteroid material", True, ["object", "rock"],
     [ASTEROID], shader("AsteroidShader", ASTEROID_SHADER), [], {"base_color": 256, "normal": 1024}),
    ("asteroid_geo", "geometry", "Asteroid geometry", True, ["object", "rock"], [ASTEROID], None, [], None),
    ("bag_random", "model", "Random bag with randomly assigned rock materials", True, ["object"],
     [BAG, TRIANGULATE, random_material(BAG_MATERIALS)], None, BAG_MATERIALS,
     {"base_color": 1024, "metallic": 512, "normal": 1024, "roughness": 512}),
    ("bag_random_geo", "geometry", "Random bag geometry with randomly assigned rock materials", True, ["object"],
     [BAG, TRIANGULATE, random_material(BAG_MATERIALS)], None, BAG_MATERIALS, None),
    ("cubesat", "model", "CubeSat with baked solar panel and frame materials", True, ["object", "spacecraft"],
     [CUBESAT], None, CUBESAT_MATERIALS, {"base_color": 512, "metallic": 256, "normal": 1024, "roughness": 256}),
    ("cubesat_geo", "geometry", "CubeSat geometry with procedural materials", True, ["object", "spacecraft"],
     [CUBESAT], None, CUBESAT_MATERIALS, None),
    ("hole_geo", "geometry", "Module with a randomized peg hole", True, ["object", "peg_in_hole"],
     [MODULE, HOLE, TRIANGULATE], None, [], None),
    ("mars_rock", "model", "Rock with a baked Mars rock material", True, ["object", "rock", "mars"],
     [ROCK], shader("MarsRockShader"), [], {"base_color": 256, "normal": 512, "roughness": 128}),
    ("mars_surface", "model", "Mars terrain with a baked surface material", True, ["terrain", "mars"],
     [surface("MarsSurface")], shader("MarsSurfaceShader"), [], {"base_color": 1024, "normal": 2048, "roughness": 512}),
    ("mars_surface_geo", "geometry", "Mars terrain geometry", True, ["terrain", "mars"],
     [surface("MarsSurface")], None, [], None),
    ("module_geo", "geometry", "Peg-in-hole module geometry", False, ["object", "peg_in_hole"], [MODULE], None, [], None),
    ("moon_rock", "model", "Rock with a baked Moon rock material", True, ["object", "rock", "moon"],
     [ROCK], shader("MoonRockShader", MOON_ROCK_SHADER), [], {"base_color": 256, "normal": 512, "roughness": 128}),
    ("moon_surface", "model", "Moon terrain with a baked surface material", True, ["terrain", "moon"],
     [surface("MoonSurface")], shader("MoonSurfaceShader"), [], {"base_color": 1024, "normal": 2048, "roughness": 512}),
    ("moon_surface_geo", "geometry", "Moon terrain geometry", True, ["terrain", "moon"],
     [surface("MoonSurface")], None, [], None),
    ("peg_geo", "geometry", "Randomized peg geometry", True, ["object", "peg_in_hole"], [PEG], None, [], None),
    ("rock_geo", "geometry", "Rock geometry", True, ["object", "rock"], [ROCK], None, [], None),
    ("scoop_random", "model", "Random scoop with randomly assigned materials", True, ["object", "tool"],
     [SCOOP, random_material(SCOOP_MATERIALS)], None, SCOOP_MATERIALS,
     {"base_color": 1024, "metallic": 512, "normal": 1024, "roughness": 512}),
    ("scoop_random_geo", "geometry", "Random scoop geometry with randomly assigned materials", True, ["object", "tool"],
     [SCOOP, random_material(SCOOP_MATERIALS)], None, SCOOP_MATERIALS, None),
    ("solar_panel_geo", "geometry", "Solar panel geometry", True, ["object", "spacecraft"], [SOLAR_PANEL], None, [], None),
]


def resources_for(modifiers, material, named_materials):
    groups = [modifier["group"] for modifier, _ in modifiers if modifier["kind"] == "geometry_nodes"]
    if material is not None:
        groups.append(material["group"])
    groups.extend(MATERIALS[key]["group"] for key in named_materials)
    return sorted({group_resource(group): group for group in groups}.items())


def asset_entry(asset_id, kind, description, randomizable, tags, modifiers, material, named_materials, texture, digests):
    parameters = {}
    for _, fields in modifiers:
        for name, parameter_type, default, bounds, field_description in fields:
            declaration = {"type": parameter_type, "default": default, **bounds, "description": field_description}
            if parameters.setdefault(name, declaration) != declaration:
                raise SystemExit(f"{asset_id}: conflicting declarations for parameter {name!r}")
    operations_object = {"modifiers": [modifier for modifier, _ in modifiers]}
    if material is not None:
        operations_object["material"] = material
    operations = {
        "schema_version": 2,
        "resources": {
            key: {
                "path": {"$path": f"blends/{GROUP_BLEND[group]}"},
                "blake3": digests[GROUP_BLEND[group]],
                "dependencies": [],
            }
            for key, group in resources_for(modifiers, material, named_materials)
        },
        "objects": {asset_id: operations_object},
    }
    if named_materials:
        operations["materials"] = {key: MATERIALS[key] for key in named_materials}
    extensions = {"blender:operations": operations}
    if texture is not None:
        maps = []
        for bake_map, resolution in texture.items():
            name = f"{bake_map}_resolution"
            parameters[name] = {
                "type": "integer",
                "default": resolution,
                "minimum": 16,
                "maximum": 16384,
                "description": f"Baked {bake_map.replace('_', ' ')} texture resolution in pixels",
            }
            maps.append({"map": bake_map, "resolution": {"$param": name}, "samples": BAKE_SAMPLES[bake_map]})
        extensions["blender:bake"] = {"schema_version": 2, "maps": maps, "unbaked_links": "use_default"}
    return {
        "kind": kind,
        "description": description,
        "randomizable": randomizable,
        "tags": tags,
        "parameters": dict(sorted(parameters.items())),
        "recipe": {
            "schema_version": 1,
            "name": asset_id,
            "kind": kind,
            "generator": "blender",
            "objects": [{"name": asset_id, "geometry": {"kind": "mesh", "mesh": {"positions": [], "triangles": []}}}],
            "extensions": extensions,
        },
    }


def check_interfaces(provenance) -> None:
    """Fail when a recipe names a node group or input that the pack blends do not provide."""
    interfaces = {item["group"]: {socket["name"] for socket in item["inputs"]} for item in provenance["blends"]}
    sources = [modifier for _, _, _, _, _, modifiers, _, _, _ in ASSETS for modifier, _ in modifiers]
    sources = [source for source in sources if source["kind"] == "geometry_nodes"]
    sources += [source for _, _, _, _, _, _, source, _, _ in ASSETS if source is not None]
    sources += list(MATERIALS.values())
    for source in sources:
        names = interfaces.get(source["group"])
        if names is None:
            raise SystemExit(f"node group {source['group']!r} is not in the pack")
        missing = sorted(set(source["inputs"]) - names)
        if missing:
            raise SystemExit(f"node group {source['group']!r} has no inputs {missing}")


def blake3_digests(pack_dir: Path, simforge: str) -> dict[str, str]:
    paths = [pack_dir / "blends" / blend for blend, _, _ in BLENDS]
    result = subprocess.run([simforge, "hash", *map(str, paths)], capture_output=True, text=True, check=True)
    records = json.loads(result.stdout)
    if len(records) != len(paths):
        raise SystemExit(f"simforge hash returned {len(records)} records for {len(paths)} files")
    return {blend: record["blake3"] for (blend, _, _), record in zip(BLENDS, records, strict=True)}


def render(provenance, digests: dict[str, str]) -> str:
    """Return the catalog JSON text for `provenance` with blend BLAKE3 `digests`."""
    if [item["blend"] for item in provenance["blends"]] != [blend for blend, _, _ in BLENDS]:
        raise SystemExit("provenance.json does not match this builder's blend list")
    check_interfaces(provenance)
    source = provenance["source"]
    document = {
        "schema_version": 1,
        "name": CATALOG_NAME,
        "version": source["version"],
        "license": source["license"],
        "description": (
            f"Procedural space assets converted from {source['distribution']} {source['version']} "
            "for the SimForge Blender backend"
        ),
        "metadata": {
            "source_distribution": source["distribution"],
            "source_version": source["version"],
            "author_blender": provenance["author_blender"],
            "resave_blender": provenance["resave_blender"],
        },
        "assets": {entry[0]: asset_entry(*entry, digests) for entry in sorted(ASSETS)},
    }
    return json.dumps(document, indent=2) + "\n"


def catalog(pack_dir: Path, simforge: str, check: bool) -> None:
    provenance = json.loads((pack_dir / "provenance.json").read_text(encoding="utf-8"))
    text = render(provenance, blake3_digests(pack_dir, simforge))
    target = pack_dir / "catalog.json"
    if check:
        if not target.is_file() or target.read_text(encoding="utf-8") != text:
            raise SystemExit(f"{target} is out of date; rerun without --check")
    else:
        target.write_text(text, encoding="utf-8")
    listed = json.loads(
        subprocess.run([simforge, "catalog", "list", str(target)], capture_output=True, text=True, check=True).stdout
    )
    listed_ids = [asset["name"] for asset in listed]
    if listed_ids != sorted(json.loads(text)["assets"]):
        raise SystemExit(f"simforge catalog list returned {listed_ids}")
    print(f"{'checked' if check else 'wrote'} {target} with {len(listed_ids)} assets")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    stage_one = commands.add_parser("author")
    stage_one.add_argument("site_dir", type=Path)
    stage_one.add_argument("stage_dir", type=Path)
    stage_two = commands.add_parser("resave")
    stage_two.add_argument("stage_dir", type=Path)
    stage_two.add_argument("pack_dir", type=Path)
    stage_three = commands.add_parser("catalog")
    stage_three.add_argument("pack_dir", type=Path)
    stage_three.add_argument("--simforge", required=True)
    stage_three.add_argument("--check", action="store_true")
    args = parser.parse_args(arguments())
    if args.command == "author":
        author(args.site_dir, args.stage_dir)
    elif args.command == "resave":
        resave(args.stage_dir, args.pack_dir)
    else:
        catalog(args.pack_dir, args.simforge, args.check)


if __name__ == "__main__":
    main()
