#[cfg(feature = "blender")]
pub mod blender;
pub mod dataset;

#[cfg(feature = "blender")]
pub use blender::BlenderResource;
pub use dataset::{Dataset, LocalDataset, OnlineDataset};

pub trait Resource {}

pub trait TextureResource: Resource {}

pub trait MeshResource: Resource {}

// TODO: Consider moving directly under Resource
pub trait ResourceDescriptor {
    fn keywords(&self) -> Vec<String>;
    fn name(&self) -> String;
    fn description(&self) -> String;
    fn version(&self) -> String;
}
