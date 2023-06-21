use super::{RealRuntime, Ros2Middleware, Runtime};
use std::ops::{Deref, DerefMut};

pub struct RealRuntimeRos2 {
    middleware: Ros2Middleware,
}

impl Deref for RealRuntimeRos2 {
    type Target = Ros2Middleware;
    fn deref(&self) -> &Self::Target {
        &self.middleware
    }
}

impl DerefMut for RealRuntimeRos2 {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.middleware
    }
}

impl Runtime for RealRuntimeRos2 {}

impl RealRuntime for RealRuntimeRos2 {}
