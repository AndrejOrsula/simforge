use super::Object;
use crate::error::Result;
use derive_more::{Deref, DerefMut};
use pyo3::{PyAny, PyObject, Python};
use std::fmt::{self, Display};

/// Wrapper for Empty (identical to Object)
#[repr(transparent)]
#[derive(Debug, Deref, DerefMut)]
pub struct Empty(Object);

impl Empty {
    pub fn try_from_active() -> Result<Self> {
        Object::from_active()?.try_into()
    }
}

impl From<PyObject> for Empty {
    fn from(value: PyObject) -> Self {
        Self(value.into())
    }
}

impl From<&PyAny> for Empty {
    fn from(value: &PyAny) -> Self {
        Self(value.into())
    }
}

impl pyo3::FromPyObject<'_> for Empty {
    fn extract(value: &pyo3::PyAny) -> pyo3::PyResult<Self> {
        Ok(Self(value.into()))
    }
}

impl pyo3::ToPyObject for Empty {
    fn to_object(&self, py: pyo3::Python<'_>) -> pyo3::PyObject {
        self.as_ref(py).to_object(py)
    }
}

impl Display for Empty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Python::with_gil(|py| write!(f, "Empty({})", self.as_ref(py)))
    }
}
