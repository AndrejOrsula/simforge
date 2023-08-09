use super::{bpy, enums::*, ID, *};
use crate::error::{Result, SimforgeError};
use pyo3::Python;

pub mod armature;
pub mod camera;
pub mod curve;
pub mod curves;
pub mod empty;
pub mod font;
pub mod gpencil;
pub mod lattice;
pub mod light;
pub mod light_probe;
pub mod mesh;
pub mod meta;
pub mod object;
pub mod pointcloud;
pub mod primitives;
pub mod speaker;
pub mod surface;
pub mod volume;

pub use empty::Empty;
pub use mesh::Mesh;
pub use object::Object;

macro_rules! impl_try_from_object_for {
    ($object_type:ident) => {
        impl TryFrom<Object> for $object_type {
            type Error = SimforgeError;

            fn try_from(value: Object) -> Result<Self> {
                Python::with_gil(|py| match value.object_type(py)? {
                    ObjectType::$object_type => Ok(value.data(py)?.into()),
                    incorrect_type => Err(SimforgeError::TypeError(format!(
                        "Blender object {name} is of type {incorrect_type}, but {correct_type} is expected",
                        name = value.name(py)?,
                        correct_type = ObjectType::$object_type,
                    ))),
                })
            }
        }
    };
}
impl_try_from_object_for!(Mesh);
impl_try_from_object_for!(Empty);
