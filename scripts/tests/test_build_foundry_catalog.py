"""Regression checks for the committed simforge-foundry catalog pack."""

from __future__ import annotations

import base64
import copy
import hashlib
import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from build_foundry_catalog import BLENDS, check_interfaces, check_record, render  # noqa: E402

PACK = Path(__file__).resolve().parents[2] / "catalogs" / "foundry"


def committed_digests(catalog: dict) -> dict[str, str]:
    """Blend BLAKE3 digests as pinned by the committed catalog, keyed like `BLENDS`."""
    digests: dict[str, str] = {}
    for asset in catalog["assets"].values():
        resources = asset["recipe"]["extensions"]["blender:operations"]["resources"]
        for resource in resources.values():
            blend = resource["path"]["$path"].removeprefix("blends/")
            if digests.setdefault(blend, resource["blake3"]) != resource["blake3"]:
                raise AssertionError(f"{blend} is pinned with two digests")
    return digests


class FoundryCatalogTests(unittest.TestCase):
    def setUp(self) -> None:
        self.text = (PACK / "catalog.json").read_text(encoding="utf-8")
        self.catalog = json.loads(self.text)
        self.provenance = json.loads((PACK / "provenance.json").read_text(encoding="utf-8"))

    def test_committed_catalog_renders_from_committed_provenance(self) -> None:
        digests = committed_digests(self.catalog)
        self.assertEqual(sorted(digests), sorted(blend for blend, _, _ in BLENDS))
        self.assertEqual(render(self.provenance, digests), self.text)

    def test_pack_holds_exactly_the_built_blends(self) -> None:
        on_disk = sorted(path.relative_to(PACK / "blends").as_posix() for path in (PACK / "blends").rglob("*.blend"))
        self.assertEqual(on_disk, sorted(blend for blend, _, _ in BLENDS))
        self.assertTrue((PACK / "LICENSE-CC0").read_text(encoding="utf-8").strip())
        self.assertEqual(self.catalog["license"], "CC0-1.0")

    def test_unknown_node_group_input_is_rejected(self) -> None:
        provenance = copy.deepcopy(self.provenance)
        rock = next(item for item in provenance["blends"] if item["group"] == "Rock")
        rock["inputs"] = [socket for socket in rock["inputs"] if socket["name"] != "scale_std"]
        with self.assertRaisesRegex(SystemExit, "Rock.*scale_std"):
            check_interfaces(provenance)

    def test_missing_node_group_is_rejected(self) -> None:
        provenance = copy.deepcopy(self.provenance)
        provenance["blends"] = [item for item in provenance["blends"] if item["group"] != "Cubesat"]
        with self.assertRaisesRegex(SystemExit, "Cubesat"):
            check_interfaces(provenance)

    def test_changed_blend_list_is_rejected(self) -> None:
        provenance = copy.deepcopy(self.provenance)
        provenance["blends"].reverse()
        with self.assertRaisesRegex(SystemExit, "blend list"):
            render(provenance, committed_digests(self.catalog))


class RecordTests(unittest.TestCase):
    def setUp(self) -> None:
        self.directory = tempfile.TemporaryDirectory()
        self.site = Path(self.directory.name)
        self.dist_info = self.site / "simforge_foundry-0.3.1.dist-info"
        self.dist_info.mkdir()
        rows = []
        for _, script, _ in BLENDS:
            member = self.site / "simforge_foundry" / script
            member.parent.mkdir(parents=True, exist_ok=True)
            member.write_text(f"# {script}\n", encoding="utf-8")
            digest = base64.urlsafe_b64encode(hashlib.sha256(member.read_bytes()).digest()).rstrip(b"=")
            rows.append(f"simforge_foundry/{script},sha256={digest.decode()},{member.stat().st_size}")
        self.record = self.dist_info / "RECORD"
        self.record.write_text("\n".join(rows) + "\n", encoding="utf-8")

    def tearDown(self) -> None:
        self.directory.cleanup()

    def test_matching_scripts_pass(self) -> None:
        check_record(self.site, self.dist_info)

    def test_modified_script_is_rejected(self) -> None:
        script = self.site / "simforge_foundry" / BLENDS[0][1]
        script.write_text("# changed\n", encoding="utf-8")
        with self.assertRaisesRegex(SystemExit, "does not match its RECORD hash"):
            check_record(self.site, self.dist_info)

    def test_script_missing_from_record_is_rejected(self) -> None:
        lines = self.record.read_text(encoding="utf-8").splitlines()[1:]
        self.record.write_text("\n".join(lines) + "\n", encoding="utf-8")
        with self.assertRaisesRegex(SystemExit, "RECORD has no sha256"):
            check_record(self.site, self.dist_info)


if __name__ == "__main__":
    unittest.main()
