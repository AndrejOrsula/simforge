//! SimForge is a framework for the procedural generation of simulation environments suitable for
//! robot learning.

pub mod env;
pub mod runtime;
pub mod task;
pub mod utils;

// Internal re-exports for convenience
use utils::result::Result;

// Public API re-exports
pub use utils::{error::SimforgeError, result::SimforgeResult};
