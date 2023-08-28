pub mod middleware;
pub mod real;
pub mod sim;
pub mod viz;

pub use middleware::Middleware;
#[cfg(feature = "ros2")]
pub use middleware::Ros2Middleware;
#[cfg(feature = "zenoh")]
pub use middleware::ZenohMiddleware;

pub use real::RealRuntime;
#[cfg(feature = "ros2")]
pub use real::RealRuntimeRos2;

#[cfg(feature = "bevy")]
pub use sim::BevyRuntime;
#[cfg(feature = "gazebo")]
pub use sim::GazeboRuntime;
#[cfg(feature = "isaac_sim")]
pub use sim::IsaacSimRuntime;
#[cfg(feature = "mujuco")]
pub use sim::MuJoCoRuntime;
pub use sim::SimRuntime;

#[cfg(feature = "rerun")]
pub use viz::RerunRuntime;
pub use viz::VisualRuntime;

pub trait Runtime {}
