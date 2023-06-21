use super::Model;

pub mod camera;
pub mod contact;
pub mod force_torque;
pub mod imu;
pub mod lidar;

pub use camera::Camera;
pub use contact::ContactSensor;
pub use force_torque::ForceTorqueSensor;
pub use imu::Imu;
pub use lidar::Lidar;

pub trait Sensor: Model {}
