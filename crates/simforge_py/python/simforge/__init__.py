"""Thin Python API for portable SimForge recipes and native generation."""

import os
from typing import Any

from ._simforge import (
    BackendError,
    CacheError,
    CancelledError,
    InvalidRecipeError,
    SimForgeError,
    UnsupportedError,
    _analyze_recipe,
    _verify_artifacts,
    capabilities,
    evaluate_graph,
    generate,
    validate_recipe,
)

__all__ = [
    "BackendError",
    "CacheError",
    "CancelledError",
    "InvalidRecipeError",
    "SimForgeError",
    "UnsupportedError",
    "analyze_recipe",
    "capabilities",
    "evaluate_graph",
    "generate",
    "validate_recipe",
    "verify_artifacts",
]


def _checked_u64(value: object, name: str) -> int:
    if type(value) is not int or not 0 <= value <= 18_446_744_073_709_551_615:
        raise InvalidRecipeError(
            f"{name} must be an integer between 0 and 18446744073709551615"
        )
    return value


def verify_artifacts(
    path: str | os.PathLike[str],
    formats: list[str] | None = None,
    max_bytes: int = 4294967296,
) -> dict[str, Any]:
    """Verify a delivered directory or manifest without modifying its files."""
    return _verify_artifacts(path, formats, _checked_u64(max_bytes, "max_bytes"))


def analyze_recipe(
    recipe: str | dict[str, Any], seed: int = 0
) -> dict[str, Any]:
    """Analyze a native recipe without exporting artifacts or writing files."""
    return _analyze_recipe(recipe, _checked_u64(seed, "seed"))
