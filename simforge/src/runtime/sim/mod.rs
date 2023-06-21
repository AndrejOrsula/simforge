use super::Runtime;

pub mod bevy;
pub mod gazebo;
pub mod isaac_sim;
pub mod mujoco;

pub use bevy::BevyRuntime;
pub use gazebo::GazeboRuntime;
pub use isaac_sim::IsaacSimRuntime;
pub use mujoco::MuJoCoRuntime;

pub trait SimRuntime: Runtime {}
