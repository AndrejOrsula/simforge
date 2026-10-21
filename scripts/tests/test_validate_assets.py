"""Malformed-manifest handling of the independent native export reader."""
from __future__ import annotations

import json
import tempfile
import unittest
from pathlib import Path

from scripts.validate_assets import ValidationError, artifact_paths, read_manifest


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


if __name__ == "__main__":
    unittest.main()
