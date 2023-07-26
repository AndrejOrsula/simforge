pub mod attribute;
pub mod category;
pub mod resource;

pub use attribute::{Geometry, Material};
pub use category::{robot, sensor, terrain, Robot, Sensor, Terrain};
#[cfg(feature = "blender")]
pub use resource::blender::{BlenderGeometryNodes, BlenderProject};
pub use resource::Resource;

pub trait Model {}
