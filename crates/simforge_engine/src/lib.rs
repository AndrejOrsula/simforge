//! Generator registration, deterministic batches, and validated artifact caching.
//!
//! Register generators explicitly, then call [`Engine::generate`] or
//! [`Engine::generate_cancellable`]. A successful call returns one
//! [`GenerationRecord`] per requested variant. Each variant is staged and
//! published independently; an error on a later variant can leave earlier
//! records published.

mod engine;
mod verify;

pub use engine::{
    BatchOptions, Engine, GenerateOptions, GenerationBatch, GenerationJob, GenerationJobResult,
    GenerationRecord, MAX_MANIFEST_BYTES,
};
pub use verify::{
    VerificationReport, VerifyOptions, verify_artifacts, verify_artifacts_cancellable,
};
