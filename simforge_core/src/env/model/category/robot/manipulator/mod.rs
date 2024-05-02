use super::Robot;

pub mod articulated;
pub mod parallel;

pub use articulated::ArticulatedManipulator;
pub use parallel::ParallelManipulator;

pub trait Manipulator: Robot {}
