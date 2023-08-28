use super::Robot;

pub mod articulated;
pub mod manipulator;
pub mod parallel;

pub use articulated::ArticulatedManipulator;
pub use manipulator::Manipulator;
pub use parallel::ParallelManipulator;
