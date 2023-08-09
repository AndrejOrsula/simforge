use super::{enums::ObjectModifierType, Object};
use crate::{error::Result, macros::*};
use derive_more::{Deref, DerefMut};
use pyo3::{intern, PyAny, PyObject, Python};
use std::fmt::{self, Display};

/// Wrapper around <https://docs.blender.org/api/latest/bpy.types.Modifier.html#bpy.types.Modifier>
#[repr(transparent)]
#[derive(Debug, Deref, DerefMut)]
pub struct Modifier(PyObject);

impl Modifier {
    pub fn new(py: Python, object: Object, name: &str, r#type: ObjectModifierType) -> Result<Self> {
        object.modifiers(py)?.new(py, name, r#type)
    }

    pub fn modifier_type(&self, py: Python) -> Result<ObjectModifierType> {
        Ok(self.call_method0(py, intern!(py, "type"))?.extract(py)?)
    }

    bind_python! {
        { self.execution_time => pub execution_time(&self, py: Python) -> Result<f32> }
        { self.execution_time = pub set_execution_time(&mut self, py: Python, value: f32) }
        { self.is_active => pub is_active(&self, py: Python) -> Result<bool> }
        { self.is_active = pub set_is_active(&mut self, py: Python, value: bool) }
        { self.is_override_data => pub is_override_data(&self, py: Python) -> Result<bool> }
        { self.name => pub name(&self, py: Python) -> Result<String> }
        { self.name = pub set_name(&mut self, py: Python, value: bool) }
        { self.show_expanded => pub show_expanded(&self, py: Python) -> Result<bool> }
        { self.show_expanded = pub set_show_expanded(&mut self, py: Python, value: &str) }
        { self.show_in_editmode => pub show_in_editmode(&self, py: Python) -> Result<bool> }
        { self.show_in_editmode = pub set_show_in_editmode(&mut self, py: Python, value: bool) }
        { self.show_on_cage => pub show_on_cage(&self, py: Python) -> Result<bool> }
        { self.show_on_cage = pub set_show_on_cage(&mut self, py: Python, value: bool) }
        { self.show_render => pub show_render(&self, py: Python) -> Result<bool> }
        { self.show_render = pub set_show_render(&mut self, py: Python, value: bool) }
        { self.show_viewport => pub show_viewport(&self, py: Python) -> Result<bool> }
        { self.show_viewport = pub set_show_viewport(&mut self, py: Python, value: bool) }
        { self.use_apply_on_spline => pub use_apply_on_spline(&self, py: Python) -> Result<bool> }
        { self.use_apply_on_spline = pub set_use_apply_on_spline(&mut self, py: Python, value: bool) }
    }
}

impl From<PyObject> for Modifier {
    fn from(value: PyObject) -> Self {
        Self(value)
    }
}

impl From<&PyAny> for Modifier {
    fn from(value: &PyAny) -> Self {
        Self(value.into())
    }
}

impl pyo3::FromPyObject<'_> for Modifier {
    fn extract(value: &pyo3::PyAny) -> pyo3::PyResult<Self> {
        Ok(Self(value.into()))
    }
}

impl pyo3::ToPyObject for Modifier {
    fn to_object(&self, py: pyo3::Python<'_>) -> pyo3::PyObject {
        self.as_ref(py).to_object(py)
    }
}

impl Display for Modifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Python::with_gil(|py| write!(f, "Modifier({})", self.as_ref(py)))
    }
}
