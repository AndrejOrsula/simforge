use super::Model;

pub mod heightmap;

pub trait Terrain: Model {}

pub use heightmap::Heightmap;
