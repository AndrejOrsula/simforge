use super::Model;

pub mod heightmap;

pub use heightmap::Heightmap;

pub trait Terrain: Model {}
