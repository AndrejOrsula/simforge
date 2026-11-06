//! Blender 5.2.2 generator backed by the BLR owner-thread runtime.

pub mod bake;
mod dependencies;
pub mod resources;

mod blender_generator;
pub use blender_generator::BlenderGenerator;
pub mod worker;
