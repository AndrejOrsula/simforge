//! The in-process Blender generator: recipe validation, scene construction, Geometry Nodes,
//! materials and export, all on BLR's owning thread.

mod export;
mod generator;
mod geometry_nodes;
mod materials;
mod validation;

pub use generator::BlenderGenerator;
pub(crate) use generator::disable_scripts_auto_execute;
pub(crate) use materials::make_material;
