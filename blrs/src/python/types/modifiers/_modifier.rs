use crate::{
    enums::ModifierType,
    error::Result,
    types::{BpyStruct, Object},
};
use derive_more::{Deref, DerefMut, Display};
use pyo3::{intern, PyAny, PyObject, Python};
use pyo3_macros_more::bind_python;

/// Wrapper around <https://docs.blender.org/api/latest/bpy.types.Modifier.html>
#[repr(transparent)]
#[derive(Clone, Debug, Deref, DerefMut, Display)]
pub struct Modifier(PyObject);

impl BpyStruct for Modifier {}

impl Modifier {
    pub fn new(py: Python, object: Object, name: &str, r#type: ModifierType) -> Result<Self> {
        Ok(object.modifiers(py)?.new(py, name, r#type)?)
    }

    pub fn remove(self, py: Python, object: Object) -> Result<()> {
        Ok(object.modifiers(py)?.remove(py, self)?)
    }

    pub fn modifier_type(&self, py: Python) -> Result<ModifierType> {
        Ok(self.getattr(py, intern!(py, "type"))?.extract(py)?)
    }

    bind_python! { self.execution_time => pub fn execution_time(&self, py: Python) -> Result<f32> }
    bind_python! { self.execution_time = pub fn set_execution_time(&mut self, py: Python, value: f32) }
    bind_python! { self.is_active => pub fn is_active(&self, py: Python) -> Result<bool> }
    bind_python! { self.is_active = pub fn set_is_active(&mut self, py: Python, value: bool) }
    bind_python! { self.is_override_data => pub fn is_override_data(&self, py: Python) -> Result<bool> }
    bind_python! { self.name => pub fn name(&self, py: Python) -> Result<String> }
    bind_python! { self.name = pub fn set_name(&mut self, py: Python, value: bool) }
    bind_python! { self.show_expanded => pub fn show_expanded(&self, py: Python) -> Result<bool> }
    bind_python! { self.show_expanded = pub fn set_show_expanded(&mut self, py: Python, value: &str) }
    bind_python! { self.show_in_editmode => pub fn show_in_editmode(&self, py: Python) -> Result<bool> }
    bind_python! { self.show_in_editmode = pub fn set_show_in_editmode(&mut self, py: Python, value: bool) }
    bind_python! { self.show_on_cage => pub fn show_on_cage(&self, py: Python) -> Result<bool> }
    bind_python! { self.show_on_cage = pub fn set_show_on_cage(&mut self, py: Python, value: bool) }
    bind_python! { self.show_render => pub fn show_render(&self, py: Python) -> Result<bool> }
    bind_python! { self.show_render = pub fn set_show_render(&mut self, py: Python, value: bool) }
    bind_python! { self.show_viewport => pub fn show_viewport(&self, py: Python) -> Result<bool> }
    bind_python! { self.show_viewport = pub fn set_show_viewport(&mut self, py: Python, value: bool) }
    bind_python! { self.use_apply_on_spline => pub fn use_apply_on_spline(&self, py: Python) -> Result<bool> }
    bind_python! { self.use_apply_on_spline = pub fn set_use_apply_on_spline(&mut self, py: Python, value: bool) }
}

impl From<pyo3::PyObject> for Modifier {
    fn from(value: pyo3::PyObject) -> Self {
        Self(value)
    }
}

impl From<&pyo3::PyAny> for Modifier {
    fn from(value: &pyo3::PyAny) -> Self {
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
