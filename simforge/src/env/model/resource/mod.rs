#[cfg(feature = "blender")]
pub mod blender;
pub mod dataset;

#[cfg(feature = "blender")]
pub use blender::{BlenderGeometryNodes, BlenderProject};
pub use dataset::{Dataset, LocalDataset, OnlineDataset};

pub trait Resource {}

pub trait TextureResource: Resource {}

pub trait MeshResource: Resource {}

pub trait ResourceDescriptor {
    fn keywords(&self) -> Vec<String>;
    fn name(&self) -> String;
    fn description(&self) -> String;
    fn version(&self) -> String;
}
