pub mod blender;
pub mod dataset;

pub use blender::{BlenderGeometryNodes, BlenderProject};
pub use dataset::{Dataset, LocalDataset, OnlineDataset};

pub trait Resource {}
