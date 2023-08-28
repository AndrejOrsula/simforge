pub mod attribute;
pub mod category;
pub mod resource;

pub use attribute::{Geometry, Material};
pub use category::{light, robot, sensor, terrain, Light, Robot, Sensor, Terrain};
pub use resource::{Dataset, Resource};

pub trait Model {}
