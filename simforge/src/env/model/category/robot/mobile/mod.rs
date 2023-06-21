use super::Robot;

pub mod aerial;
pub mod legged;
pub mod spacecraft;
pub mod tracked;
pub mod underwater;
pub mod wheeled;

pub use aerial::AerialRobot;
pub use legged::LeggedRobot;
pub use spacecraft::Spacecraft;
pub use tracked::TrackedRobot;
pub use underwater::UnderwaterRobot;
pub use wheeled::WheeledRobot;

pub trait MobileRobot: Robot {}
