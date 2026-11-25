//! Generate, analyze and verify procedural 3D assets.

#[cfg(feature = "gymnasium")]
pub use simforge_agent as agent;
pub use simforge_core as core;
pub use simforge_engine as engine;
pub use simforge_format as format;
pub use simforge_graph as graph;
pub use simforge_native as native;

/// CLI entry point for builds with additional generators.
pub mod cli;

pub use simforge_core::{
    AssetKind, AssetManifest, AssetRecipe, Bounds, CancellationToken, Error, ExecutionModel,
    GenerationLimits, GenerationOutput, GenerationRequest, Generator, GeneratorDescriptor,
    GeometryStats, Material, Mesh, MeshObject, ObjectSpec, OutputFormat, ParseOutputFormatError,
    ProducedArtifact, Scene, Seed, Transform,
};
pub use simforge_engine::{
    BatchOptions, Engine, GenerateOptions, GenerationBatch, GenerationJob, GenerationJobResult,
    GenerationRecord, MAX_MANIFEST_BYTES, VerificationReport, VerifyOptions, verify_artifacts,
    verify_artifacts_cancellable,
};
pub use simforge_native::{
    MeshQuality, NativeAnalysis, NativeGenerator, NativeQualityAnalysis, ObjectQuality, analyze,
    analyze_cancellable, analyze_quality, analyze_quality_cancellable, mesh_quality,
    mesh_quality_cancellable,
};
