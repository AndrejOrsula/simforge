"""Type descriptions for SimForge's native Python API."""

import os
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


class _Capabilities(TypedDict):
    generators: list[_GeneratorDescriptor]
    backends: list[str]


class SimForgeError(Exception): ...
class InvalidRecipeError(SimForgeError): ...
class UnsupportedError(SimForgeError): ...
class BackendError(SimForgeError): ...
class CacheError(SimForgeError): ...
class CancelledError(SimForgeError): ...


def validate_recipe(recipe: str | dict[str, Any]) -> _ValidationResult: ...


def capabilities() -> _Capabilities: ...


def evaluate_graph(
    graph: str | dict[str, Any], seed: int = 0
) -> _Mesh: ...


def generate(
    recipe: str | dict[str, Any],
    output_dir: str | os.PathLike[str],
    formats: list[str] | None = None,
    seed: int = 0,
    count: int = 1,
    use_cache: bool = True,
) -> list[_GenerationResult]: ...


def verify_artifacts(
    path: str | os.PathLike[str],
    formats: list[str] | None = None,
    max_bytes: int = 4294967296,
) -> _VerificationReport: ...


def analyze_recipe(recipe: str | dict[str, Any], seed: int = 0) -> _NativeAnalysis: ...


__all__: list[str]
