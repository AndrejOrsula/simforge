use crate::macros::*;
use derive_more::{Deref, DerefMut};
use pyo3::{PyAny, PyObject, Python};
use std::fmt::{self, Display};

/// Wrapper around <https://docs.blender.org/api/latest/bpy.types.bpy_prop_collection.html>
#[repr(transparent)]
#[derive(Debug, Deref, DerefMut)]
pub struct Collection(PyObject);

impl Collection {
    bind_python! {
        {
            /// Get <https://docs.blender.org/api/latest/bpy.types.bpy_prop_collection.html#bpy.types.bpy_prop_collection.find>
            self.find() => pub find(&self, py: Python, key: &str) -> Result<usize>
        }
        {
            /// Get <https://docs.blender.org/api/latest/bpy.types.bpy_prop_collection.html#bpy.types.bpy_prop_collection.get>
            self.get() => pub get(&self, py: Python, key: &str) -> Result<&PyAny>
        }
        {
            /// Get <https://docs.blender.org/api/latest/bpy.types.bpy_prop_collection.html#bpy.types.bpy_prop_collection.items>
            self.items() => pub items(&self, py: Python) -> Result<Vec<(String, &PyAny)>>
        }
        {
            /// Get <https://docs.blender.org/api/latest/bpy.types.bpy_prop_collection.html#bpy.types.bpy_prop_collection.keys>
            self.keys() => pub keys(&self, py: Python) -> Result<Vec<String>>
        }
        {
            /// Get <https://docs.blender.org/api/latest/bpy.types.bpy_prop_collection.html#bpy.types.bpy_prop_collection.values>
            self.values() => pub values(&self, py: Python) -> Result<Vec<&PyAny>>
        }
    }
}

impl From<PyObject> for Collection {
    fn from(value: PyObject) -> Self {
        Self(value)
    }
}

impl From<&PyAny> for Collection {
    fn from(value: &PyAny) -> Self {
        Self(value.into())
    }
}

impl pyo3::FromPyObject<'_> for Collection {
    fn extract(value: &pyo3::PyAny) -> pyo3::PyResult<Self> {
        Ok(Self(value.into()))
    }
}

impl Display for Collection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Python::with_gil(|py| write!(f, "Collection({})", self.as_ref(py)))
    }
}
