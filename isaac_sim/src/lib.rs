//! Rust bindings for Isaac Sim.
pub mod app;
pub mod config;
pub mod enums;
pub mod omni;
pub mod utils;

/// Prelude module for the isaac_sim crate that re-exports the most commonly used items.
pub mod prelude {
    pub use crate::app::SimulationApp;
    pub use crate::config::SimulationConfig;
    pub use crate::error::IsaacSimError;
    pub use crate::omni;
    pub use crate::result::IsaacSimResult;
    pub use crate::version::{
        isaac_sim_version, isaac_sim_version_major, isaac_sim_version_minor,
        isaac_sim_version_patch,
    };
}

pub use app::SimulationApp;
pub use config::SimulationConfig;
pub use enums::*;
pub(crate) use utils::macros;
pub use utils::{
    error::{self, IsaacSimError},
    result::{self, IsaacSimResult},
    version,
};
