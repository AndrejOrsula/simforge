//! Generator registry, bounded batches, staged publication, and cache validation.
//! Variants publish independently. A later batch failure can leave earlier results
//! available.

mod engine;
mod verify;

pub use engine::{
    BatchOptions, Engine, GenerateOptions, GenerationBatch, GenerationJob, GenerationJobResult,
    GenerationRecord, MAX_MANIFEST_BYTES,
};
pub use verify::{
    VerificationReport, VerifyOptions, verify_artifacts, verify_artifacts_cancellable,
};
