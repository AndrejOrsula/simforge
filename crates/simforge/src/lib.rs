//! Public `SimForge` facade.
//!
//! The portable crates are re-exported as modules so applications can start
//! with `simforge` and add narrower crate dependencies only when useful.

pub use simforge_agent as agent;
pub use simforge_core as core;
pub use simforge_engine as engine;
pub use simforge_format as format;
pub use simforge_graph as graph;
pub use simforge_native as native;

#[cfg(feature = "blender")]
pub use simforge_blender as blender;

#[cfg(feature = "blender")]
#[doc(hidden)]
pub mod blender_worker;

pub use simforge_core::{
    AssetKind, AssetManifest, AssetRecipe, Bounds, CancellationToken, Error, ExecutionModel,
    GenerationLimits, GenerationOutput, GenerationRequest, Generator, GeneratorDescriptor,
    GeometryStats, Material, Mesh, MeshObject, ObjectSpec, OutputFormat, ParseOutputFormatError,
    ProducedArtifact, Scene, Seed, Transform,
};
pub use simforge_engine::{
    Engine, GenerateOptions, GenerationRecord, MAX_MANIFEST_BYTES, VerificationReport,
    VerifyOptions, verify_artifacts, verify_artifacts_cancellable,
};
pub use simforge_native::{NativeAnalysis, NativeGenerator, analyze, analyze_cancellable};
