use super::{super::Modifier, enums::ObjectModifierType, Collection};
use crate::macros::*;
use derive_more::{Deref, DerefMut};
use pyo3::{PyAny, PyObject, Python};
use std::fmt::{self, Display};

/// Wrapper around <https://docs.blender.org/api/latest/bpy.types.bpy_prop_collection.html>
#[repr(transparent)]
#[derive(Debug, Deref, DerefMut)]
pub struct ObjectModifiers(Collection);

impl ObjectModifiers {
    bind_python! {
        { self.active => pub active(&self, py: Python) -> Result<Modifier> }
        { self.active = pub set_active(&mut self, py: Python, value: &Modifier) }
        { self.new() => pub new(&self, py: Python, name: &str, r#type: ObjectModifierType) -> Result<Modifier> }
        { self.remove() => pub remove(&self, py: Python, modifier: Modifier) }
        { self.clear() => pub clear(&self, py: Python) }
        { self.move() => pub r#move(&self, py: Python, from_index: usize, to_index: usize) }
    }
}

impl From<Collection> for ObjectModifiers {
    fn from(value: Collection) -> Self {
        Self(value)
    }
}

impl From<PyObject> for ObjectModifiers {
    fn from(value: PyObject) -> Self {
        Self(value.into())
    }
}

impl From<&PyAny> for ObjectModifiers {
    fn from(value: &PyAny) -> Self {
        Self(value.into())
    }
}

impl pyo3::FromPyObject<'_> for ObjectModifiers {
    fn extract(value: &pyo3::PyAny) -> pyo3::PyResult<Self> {
        Ok(Self(value.into()))
    }
}

impl Display for ObjectModifiers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Python::with_gil(|py| write!(f, "ObjectModifiers({})", self.as_ref(py)))
    }
}
