pub mod attribute;
pub mod category;
pub mod resource;

pub use attribute::{Geometry, Material};
pub use category::{robot, sensor, terrain, Robot, Sensor, Terrain};
pub use resource::Resource;

pub trait Model {}
