#!/usr/bin/env python3
"""Enforce the one narrowly bounded cargo-deny advisory exception.

The exception belongs to the Blender workspace lock (paste reaches it through BLR); the
portable root and Python locks must not contain paste at all.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path
from typing import Any

try:
    import tomllib
except ModuleNotFoundError:  # Python 3.10
    try:
        import tomli as tomllib
    except ModuleNotFoundError:
        tomllib = None
if not callable(getattr(tomllib, "loads", None)):
    # An empty `tomli` directory on the path imports as a namespace package without a parser.
    tomllib = None


REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"
PASTE_VERSION = "1.0.15"
PASTE_CHECKSUM = "57c0d7b74b563b49d38dae00a0c37d4d6de9b432382b2892f0574ddcae73fd0a"
PULP_VERSION = "0.22.3"
PULP_CHECKSUM = "046aa45b989642ec2e4717c8e72d677b13edd831a4d3b6cf37d9a3e54912496a"
ADVISORY = "RUSTSEC-2024-0436"
BLENDER_LOCK = "crates/simforge_blender/Cargo.lock"
PORTABLE_LOCKS = ("Cargo.lock", "crates/simforge_py/Cargo.lock")
DEPENDENCY = re.compile(r"^paste ([^\s()]+)(?: \(([^()]+)\))?$")


class GuardError(Exception):
    """A lock graph or cargo-deny exception exceeds the approved scope."""


def packages(lock: dict[str, Any], label: str) -> list[dict[str, Any]]:
    found = lock.get("package")
    if not isinstance(found, list) or not all(isinstance(item, dict) for item in found):
        raise GuardError(f"{label}: lockfile has no valid package list")
    return found


def named_package(
    lock_packages: list[dict[str, Any]],
    name: str,
    version: str,
    checksum: str,
    label: str,
) -> dict[str, Any]:
    matches = [package for package in lock_packages if package.get("name") == name]
    if len(matches) != 1:
        raise GuardError(
            f"{label}: expected exactly one {name} package, found {len(matches)}"
        )
    package = matches[0]
    if package.get("version") != version:
        raise GuardError(f"{label}: {name} version must be {version}")
    if package.get("source") != REGISTRY:
        raise GuardError(f"{label}: {name} must come from the crates.io registry")
    if package.get("checksum") != checksum:
        raise GuardError(f"{label}: {name} checksum changed")
    return package


def paste_reference(dependency: str) -> tuple[str | None, str | None] | None:
    """Return a Cargo lock dependency's paste version/source, if it names paste."""
    if dependency == "paste":
        return None, None
    if not dependency.startswith("paste "):
        return None
    match = DEPENDENCY.fullmatch(dependency)
    if match is None:
        raise GuardError(f"malformed paste dependency reference: {dependency!r}")
    return match.group(1), match.group(2)


def references_to_paste(
    lock_packages: list[dict[str, Any]], label: str
) -> list[tuple[dict[str, Any], str | None, str | None]]:
    references = []
    for package in lock_packages:
        dependencies = package.get("dependencies", [])
        if not isinstance(dependencies, list) or not all(
            isinstance(item, str) for item in dependencies
        ):
            raise GuardError(
                f"{label}: malformed dependencies for {package.get('name')!r}"
            )
        for dependency in dependencies:
            parsed = paste_reference(dependency)
            if parsed is not None:
                references.append((package, parsed[0], parsed[1]))
    return references


def validate_deny(deny: dict[str, Any]) -> None:
    advisories = deny.get("advisories")
    if not isinstance(advisories, dict):
        raise GuardError("deny.toml: missing advisories table")
    ignored = advisories.get("ignore")
    if (
        not isinstance(ignored, list)
        or len(ignored) != 1
        or not isinstance(ignored[0], dict)
        or set(ignored[0]) != {"id", "reason"}
        or ignored[0].get("id") != ADVISORY
        or not isinstance(ignored[0].get("reason"), str)
        or not ignored[0]["reason"].strip()
    ):
        raise GuardError(
            f"deny.toml: advisories.ignore must contain only {ADVISORY} with a non-empty reason"
        )


def validate_reference_identity(
    references: list[tuple[dict[str, Any], str | None, str | None]],
    paste: dict[str, Any],
) -> None:
    for _, version, source in references:
        if version is not None and version != paste["version"]:
            raise GuardError(
                f"{BLENDER_LOCK}: paste dependency reference has an unexpected version"
            )
        if source is not None and source != paste["source"]:
            raise GuardError(
                f"{BLENDER_LOCK}: paste dependency reference has an unexpected source"
            )


def validate(
    blender_lock: dict[str, Any],
    portable_locks: dict[str, dict[str, Any]],
    deny: dict[str, Any],
) -> None:
    validate_deny(deny)
    blender_packages = packages(blender_lock, BLENDER_LOCK)
    paste = named_package(
        blender_packages, "paste", PASTE_VERSION, PASTE_CHECKSUM, BLENDER_LOCK
    )
    pulp = named_package(
        blender_packages, "pulp", PULP_VERSION, PULP_CHECKSUM, BLENDER_LOCK
    )
    references = references_to_paste(blender_packages, BLENDER_LOCK)
    validate_reference_identity(references, paste)
    parents = [package for package, _, _ in references]
    if len(parents) != 1 or parents[0] is not pulp:
        names = sorted(str(package.get("name")) for package in parents)
        raise GuardError(
            f"{BLENDER_LOCK}: paste must have exactly one direct parent, registry pulp "
            f"{PULP_VERSION}; found {names}"
        )
    for label, lock in portable_locks.items():
        validate_portable(lock, label)


def validate_portable(lock: dict[str, Any], label: str) -> None:
    lock_packages = packages(lock, label)
    if any(package.get("name") == "paste" for package in lock_packages) or (
        references_to_paste(lock_packages, label)
    ):
        raise GuardError(f"{label}: paste must remain absent")


def read_toml(path: Path) -> dict[str, Any]:
    try:
        return tomllib.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        raise GuardError(f"cannot read valid TOML from {path}: {error}") from error


def check_repository(root: Path) -> None:
    if tomllib is None:
        raise GuardError(
            "Python 3.11+ or Python 3.10 with a working tomli (one providing loads) is required"
        )
    validate(
        read_toml(root / BLENDER_LOCK),
        {label: read_toml(root / label) for label in PORTABLE_LOCKS},
        read_toml(root / "deny.toml"),
    )


def main() -> int:
    root = Path(__file__).resolve().parents[1]
    try:
        check_repository(root)
    except GuardError as error:
        print(f"dependency exception guard: {error}", file=sys.stderr)
        return 1
    print(
        f"dependency exception guard: {ADVISORY} remains bounded to registry paste "
        f"{PASTE_VERSION} <- pulp {PULP_VERSION} in {BLENDER_LOCK}; the root and Python locks are clean"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
