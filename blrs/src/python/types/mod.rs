pub mod bpy_id;
pub mod bpy_struct;
pub mod collections;
pub mod materials;
pub mod modifiers;
pub mod nodes;
pub mod objects;
pub mod scene;

pub use bpy_id::BpyID;
pub use bpy_struct::BpyStruct;
pub use collections::{Collection, CollectionImpl};
pub use materials::Material;
pub use modifiers::Modifier;
pub use nodes::{Node, NodeTree};
pub use objects::{Camera, Curve, CurveImpl, Empty, Light, Mesh, Object};
pub use scene::{Scene, Screen, SpaceView3D, ViewLayer, Window, World};

// pub type Addon<'py> = &'py pyo3::PyAny;
// pub type AddonPreferences<'py> = &'py pyo3::PyAny;
// pub type Addons<'py> = &'py pyo3::PyAny;
