use super::{middleware::Ros2Middleware, Runtime};

pub mod ros2;

pub use ros2::RealRuntimeRos2;

pub trait RealRuntime: Runtime {}
