use super::Runtime;

#[cfg(feature = "rerun")]
pub mod rerun;

#[cfg(feature = "rerun")]
pub use rerun::RerunRuntime;

pub trait VisualRuntime: Runtime {}
