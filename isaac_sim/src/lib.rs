//! Rust bindings for Isaac Sim.
pub mod simulation_app;
pub mod utils;

/// Prelude module for the isaac_sim crate that re-exports the most commonly used items.
pub mod prelude {
    pub use crate::error::IsaacSimError;
    pub use crate::result::IsaacSimResult;
    pub use crate::simulation_app::SimulationApp;
    pub use omniverse::{
        carb, carb_app_path, carb_app_version_compiletime, carb_app_version_runtime, omni,
        OmniError,
    };
}

pub use simulation_app::SimulationApp;
// pub(crate) use utils::macros;
pub use utils::{
    error::{self, IsaacSimError},
    result::{self, IsaacSimResult},
    version,
};
