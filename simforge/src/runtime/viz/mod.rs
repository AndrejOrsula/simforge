use super::Runtime;

pub mod rerun;

pub use rerun::RerunRuntime;

pub trait VisualRuntime: Runtime {}
