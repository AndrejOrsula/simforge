use super::Model;

pub mod manipulator;
pub mod mobile;

pub use manipulator::{ArticulatedManipulator, Manipulator, ParallelManipulator};
pub use mobile::{
    AerialRobot, LeggedRobot, MobileRobot, Spacecraft, TrackedRobot, UnderwaterRobot, WheeledRobot,
};

pub trait Robot: Model {}
