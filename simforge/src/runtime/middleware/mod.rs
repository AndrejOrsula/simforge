#[cfg(feature = "ros2")]
pub mod ros2;
#[cfg(feature = "zenoh")]
pub mod zenoh;

#[cfg(feature = "ros2")]
pub use ros2::Ros2Middleware;
#[cfg(feature = "zenoh")]
pub use zenoh::ZenohMiddleware;

pub trait Middleware {}
