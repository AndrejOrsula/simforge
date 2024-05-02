use super::{Runtime, SimRuntime};
use isaac_sim::prelude::*;

pub struct IsaacSimRuntime {}

impl Runtime for IsaacSimRuntime {}

impl SimRuntime for IsaacSimRuntime {}
