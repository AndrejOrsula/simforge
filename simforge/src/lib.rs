//! SimForge is a framework for the procedural generation of simulation environments suitable for
//! robot learning.

/// Prelude module for the simforge crate that re-exports the most commonly used items.
pub mod prelude {
    pub use crate::env::*;
    pub use crate::error::SimforgeError;
    pub use crate::runtime::*;
    pub use crate::task::*;
}

pub mod env;
mod macros;
pub mod runtime;
pub mod task;
pub mod utils;
pub use utils::error;
