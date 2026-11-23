"""Native recipe validation, analysis, generation and catalogs.

Recipe, graph and mesh JSON is capped at 1 MiB. Batch JSON is capped at 8 MiB.
Mapping encoding may hold one oversized chunk before rejection. Text limits count UTF-8 bytes.
"""

import os
from typing import Any
from collections.abc import Mapping

from ._simforge import (
    BackendError,
    CacheError,
    CancellationToken,
    CancelledError,
    InvalidRecipeError,
    SimForgeError,
    UnsupportedError,
    _analyze_recipe,
    _analyze_recipe_quality,
    _generate_batch,
    _mesh_quality,
    _verify_artifacts,
    catalog_assets,
    catalog_recipe as _catalog_recipe,
    capabilities,
    evaluate_graph,
    generate,
    load_catalog,
    validate_recipe,
)

__all__ = [
    "BackendError",
    "CacheError",
    "CancellationToken",
    "CancelledError",
    "InvalidRecipeError",
    "SimForgeError",
    "UnsupportedError",
    "analyze_recipe",
    "analyze_recipe_quality",
    "catalog_assets",
    "catalog_recipe",
    "capabilities",
    "evaluate_graph",
    "generate",
    "generate_batch",
    "load_catalog",
    "mesh_quality",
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
    *,
    cancellation: CancellationToken | None = None,
) -> dict[str, Any]:
    """Verify artifacts without modification. Requested formats require exact coverage."""
    return _verify_artifacts(
        path,
        formats,
        _checked_u64(max_bytes, "max_bytes"),
        cancellation=cancellation,
    )


def analyze_recipe(
    recipe: str | dict[str, Any], seed: int = 0, *, cancellation: CancellationToken | None = None
) -> dict[str, Any]:
    """Analyze native geometry without exporting files."""
    return _analyze_recipe(recipe, _checked_u64(seed, "seed"), cancellation=cancellation)


def mesh_quality(
    mesh: str | dict[str, Any], *, cancellation: CancellationToken | None = None
) -> dict[str, Any]:
    """Report topology by vertex index and finite surface metrics."""
    return _mesh_quality(mesh, cancellation=cancellation)


def analyze_recipe_quality(
    recipe: str | dict[str, Any], seed: int = 0, *, cancellation: CancellationToken | None = None
) -> dict[str, Any]:
    """Analyze native geometry and per-object mesh quality."""
    return _analyze_recipe_quality(
        recipe, _checked_u64(seed, "seed"), cancellation=cancellation
    )


def generate_batch(
    batch: str | dict[str, Any],
    output_dir: str | os.PathLike[str],
    formats: list[str] | None = None,
    use_cache: bool = True,
    *,
    cancellation: CancellationToken | None = None,
) -> list[dict[str, Any]]:
    """Generate native batch jobs in input order."""
    return _generate_batch(
        batch, output_dir, formats, use_cache, cancellation=cancellation
    )


def catalog_recipe(
    path: str | os.PathLike[str],
    asset: str,
    params: Mapping[str, Any] | None = None,
) -> dict[str, Any]:
    """Instantiate a catalog asset. Resolve paths beside the catalog."""
    if params is not None and not isinstance(params, Mapping):
        raise InvalidRecipeError("params must be a mapping")
    return _catalog_recipe(path, asset, None if params is None else dict(params))
