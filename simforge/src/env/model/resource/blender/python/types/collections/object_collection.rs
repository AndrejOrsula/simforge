use super::{super::ID, objects::Object, Collection};
use crate::macros::*;
use derive_more::{Deref, DerefMut};
use pyo3::{PyAny, PyObject, Python};
use std::fmt::{self, Display};

/// Wrapper around <https://docs.blender.org/api/latest/bpy.types.bpy_prop_collection.html>
#[repr(transparent)]
#[derive(Debug, Deref, DerefMut)]
pub struct ObjectCollection(Collection);

impl ObjectCollection {
    bind_python! {
        { self.new() => pub new(&self, py: Python, name: &str, object_data: impl ID) -> Result<Object> }
        { self.remove() => pub remove(&self, py: Python, object: &Object, do_unlink: bool, do_id_user: bool, do_ui_user: bool) }
        { self.tag() => pub tag(&self, py: Python, value: bool) }
    }
}

impl From<Collection> for ObjectCollection {
    fn from(value: Collection) -> Self {
        Self(value)
    }
}

impl From<PyObject> for ObjectCollection {
    fn from(value: PyObject) -> Self {
        Self(value.into())
    }
}

impl From<&PyAny> for ObjectCollection {
    fn from(value: &PyAny) -> Self {
        Self(value.into())
    }
}

impl pyo3::FromPyObject<'_> for ObjectCollection {
    fn extract(value: &pyo3::PyAny) -> pyo3::PyResult<Self> {
        Ok(Self(value.into()))
    }
}

impl Display for ObjectCollection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Python::with_gil(|py| write!(f, "ObjectCollection({})", self.as_ref(py)))
    }
}
