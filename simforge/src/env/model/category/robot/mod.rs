use super::Model;

pub mod manipulator;
pub mod mobile;
pub mod robot;

pub use manipulator::{ArticulatedManipulator, Manipulator, ParallelManipulator};
pub use mobile::{
    AerialRobot, LeggedRobot, MobileRobot, Spacecraft, TrackedRobot, UnderwaterRobot, WheeledRobot,
};
pub use robot::Robot;
