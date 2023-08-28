use super::{middleware::Ros2Middleware, Runtime};

#[cfg(feature = "ros2")]
pub mod ros2;

#[cfg(feature = "ros2")]
pub use ros2::RealRuntimeRos2;

pub trait RealRuntime: Runtime {}
