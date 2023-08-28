use super::Runtime;

#[cfg(feature = "bevy")]
pub mod bevy;
#[cfg(feature = "gazebo")]
pub mod gazebo;
#[cfg(feature = "isaac_sim")]
pub mod isaac_sim;
#[cfg(feature = "mujoco")]
pub mod mujoco;

#[cfg(feature = "bevy")]
pub use bevy::BevyRuntime;
#[cfg(feature = "gazebo")]
pub use gazebo::GazeboRuntime;
#[cfg(feature = "isaac_sim")]
pub use isaac_sim::IsaacSimRuntime;
#[cfg(feature = "mujoco")]
pub use mujoco::MuJoCoRuntime;

pub trait SimRuntime: Runtime {}
