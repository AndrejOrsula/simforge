use super::Robot;

pub mod aerial;
pub mod legged;
pub mod mobile_robot;
pub mod spacecraft;
pub mod tracked;
pub mod underwater;
pub mod wheeled;

pub use aerial::AerialRobot;
pub use legged::LeggedRobot;
pub use mobile_robot::MobileRobot;
pub use spacecraft::Spacecraft;
pub use tracked::TrackedRobot;
pub use underwater::UnderwaterRobot;
pub use wheeled::WheeledRobot;
