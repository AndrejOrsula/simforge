"""Type descriptions for SimForge's native Python API.

Recipe, graph, and raw-mesh inputs accept JSON text or mappings, with a 1 MiB
serialized JSON limit. Batch inputs have an 8 MiB limit. Mapping serialization
checks the limit while encoding, but the JSON encoder may materialize one large
string chunk before that chunk is rejected. JSON text is checked by UTF-8 byte
length.
"""

import os
from collections.abc import Mapping
from typing import Any, Literal, TypedDict


class _Mesh(TypedDict):
    positions: list[list[float]]
    triangles: list[list[int]]
    normals: list[list[float]]
    uvs: list[list[float]]


class _Bounds(TypedDict):
    min: list[float]
    max: list[float]


class _GeometryStats(TypedDict):
    objects: int
    vertices: int
    triangles: int
    bounds: _Bounds | None


class _GeneratorDescriptor(TypedDict):
    id: str
    version: str
    formats: list[str]
    execution: Literal["in_process", "isolated_process"]


class _Artifact(TypedDict):
    path: str
    format: str
    bytes: int
    blake3: str


class _Manifest(TypedDict):
    schema_version: int
    key: str
    recipe_hash: str
    generator: _GeneratorDescriptor
    seed: int
    artifacts: list[_Artifact]
    metrics: _GeometryStats
    metadata: dict[str, str]


class _GenerationResult(TypedDict):
    directory: str
    manifest: _Manifest
    cache_hit: bool


class _ValidationResult(TypedDict):
    valid: Literal[True]
    schema_version: int
    name: str
    generator: str
    objects: int
    recipe_hash: str


class _VerificationReport(TypedDict):
    schema_version: int
    directory: str
    manifest: _Manifest
    total_bytes: int


class _NativeAnalysis(TypedDict):
    schema_version: int
    recipe_hash: str
    generator: _GeneratorDescriptor
    seed: int
    metrics: _GeometryStats


class _MeshQuality(TypedDict):
    schema_version: int
    vertices: int
    triangles: int
    unique_edges: int
    boundary_edges: int
    nonmanifold_edges: int
    inconsistent_winding_edges: int
    connected_components: int
    isolated_vertices: int
    degenerate_triangles: int
    surface_area: float | None
    signed_volume: float | None


class _ObjectQuality(TypedDict):
    name: str
    quality: _MeshQuality


class _NativeQualityAnalysis(TypedDict):
    schema_version: int
    recipe_hash: str
    generator: _GeneratorDescriptor
    seed: int
    metrics: _GeometryStats
    objects: list[_ObjectQuality]


class _BatchResult(TypedDict):
    job_index: int
    record: _GenerationResult


class _Capabilities(TypedDict):
    generators: list[_GeneratorDescriptor]
    backends: list[str]


class _CatalogAsset(TypedDict):
    name: str
    kind: str
    description: str | None
    randomizable: bool
    tags: list[str]
    parameters: dict[str, dict[str, Any]]


class _AssetCatalog(TypedDict):
    schema_version: int
    name: str
    version: str
    license: str | None
    description: str | None
    metadata: dict[str, str]
    assets: dict[str, dict[str, Any]]


class SimForgeError(Exception): ...
class InvalidRecipeError(SimForgeError): ...
class UnsupportedError(SimForgeError): ...
class BackendError(SimForgeError): ...
class CacheError(SimForgeError): ...
class CancelledError(SimForgeError): ...


class CancellationToken:
    def __init__(self) -> None: ...
    def cancel(self) -> None: ...
    def is_cancelled(self) -> bool: ...
    def clone(self) -> CancellationToken: ...


def validate_recipe(recipe: str | dict[str, Any]) -> _ValidationResult: ...


def capabilities() -> _Capabilities: ...


def load_catalog(path: str | os.PathLike[str]) -> _AssetCatalog: ...


def catalog_assets(path: str | os.PathLike[str]) -> list[_CatalogAsset]: ...


def catalog_recipe(
    path: str | os.PathLike[str],
    asset: str,
    params: Mapping[str, Any] | None = None,
) -> dict[str, Any]: ...


def evaluate_graph(
    graph: str | dict[str, Any], seed: int = 0, *, cancellation: CancellationToken | None = None
) -> _Mesh: ...


def generate(
    recipe: str | dict[str, Any],
    output_dir: str | os.PathLike[str],
    formats: list[str] | None = None,
    seed: int = 0,
    count: int = 1,
    use_cache: bool = True,
    *,
    cancellation: CancellationToken | None = None,
) -> list[_GenerationResult]: ...


def verify_artifacts(
    path: str | os.PathLike[str],
    formats: list[str] | None = None,
    max_bytes: int = 4294967296,
    *,
    cancellation: CancellationToken | None = None,
) -> _VerificationReport: ...


def analyze_recipe(
    recipe: str | dict[str, Any], seed: int = 0, *, cancellation: CancellationToken | None = None
) -> _NativeAnalysis: ...


def mesh_quality(
    mesh: str | dict[str, Any], *, cancellation: CancellationToken | None = None
) -> _MeshQuality: ...


def analyze_recipe_quality(
    recipe: str | dict[str, Any], seed: int = 0, *, cancellation: CancellationToken | None = None
) -> _NativeQualityAnalysis: ...


def generate_batch(
    batch: str | dict[str, Any],
    output_dir: str | os.PathLike[str],
    formats: list[str] | None = None,
    use_cache: bool = True,
    *,
    cancellation: CancellationToken | None = None,
) -> list[_BatchResult]: ...


__all__: list[str]
