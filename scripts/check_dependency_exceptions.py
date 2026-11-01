#!/usr/bin/env python3
"""Enforce the one narrowly bounded cargo-deny advisory exception."""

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


def validate(
    root_lock: dict[str, Any], python_lock: dict[str, Any], deny: dict[str, Any]
) -> None:
    validate_deny(deny)
    root_packages = packages(root_lock, "Cargo.lock")
    paste = named_package(
        root_packages, "paste", PASTE_VERSION, PASTE_CHECKSUM, "Cargo.lock"
    )
    pulp = named_package(
        root_packages, "pulp", PULP_VERSION, PULP_CHECKSUM, "Cargo.lock"
    )
    expected_identity = (paste["version"], paste["source"])
    references = references_to_paste(root_packages, "Cargo.lock")
    for _, version, source in references:
        if version is not None and version != expected_identity[0]:
            raise GuardError(
                "Cargo.lock: paste dependency reference has an unexpected version"
            )
        if source is not None and source != expected_identity[1]:
            raise GuardError(
                "Cargo.lock: paste dependency reference has an unexpected source"
            )
    parents = [package for package, _, _ in references]
    if len(parents) != 1 or parents[0] is not pulp:
        names = sorted(str(package.get("name")) for package in parents)
        raise GuardError(
            "Cargo.lock: paste must have exactly one direct parent, registry pulp "
            f"{PULP_VERSION}; found {names}"
        )

    python_packages = packages(python_lock, "crates/simforge_py/Cargo.lock")
    python_paste_packages = [
        package for package in python_packages if package.get("name") == "paste"
    ]
    python_paste_references = references_to_paste(
        python_packages, "crates/simforge_py/Cargo.lock"
    )
    if python_paste_packages or python_paste_references:
        raise GuardError("crates/simforge_py/Cargo.lock: paste must remain absent")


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
        read_toml(root / "Cargo.lock"),
        read_toml(root / "crates/simforge_py/Cargo.lock"),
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
        "dependency exception guard: RUSTSEC-2024-0436 remains bounded to "
        "registry paste 1.0.15 <- pulp 0.22.3; standalone Python lock is clean"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
