use super::Resource;

pub mod geometry_nodes;

pub use geometry_nodes::BlenderGeometryNodes;

pub trait BlenderProject: Resource {}
