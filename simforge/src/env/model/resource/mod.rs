#[cfg(feature = "blender")]
pub mod blender;
pub mod dataset;

#[cfg(feature = "blender")]
pub use blender::{BlenderGeometryNodes, BlenderProject};
pub use dataset::{Dataset, LocalDataset, OnlineDataset};

pub trait Resource {
    fn description(&self) -> String;
    fn keywords(&self) -> Vec<String>;
}
