#!/usr/bin/env python3
"""Extract a zip archive keeping Unix file modes, which `zipfile` alone drops."""

from __future__ import annotations

import stat
import sys
import zipfile
from pathlib import Path


def extract(archive: str, target: str) -> None:
    with zipfile.ZipFile(archive) as zipped:
        for entry in zipped.infolist():
            extracted = Path(zipped.extract(entry, target))
            mode = stat.S_IMODE(entry.external_attr >> 16)
            if mode:
                extracted.chmod(mode)


if __name__ == "__main__":
    extract(*sys.argv[1:])
