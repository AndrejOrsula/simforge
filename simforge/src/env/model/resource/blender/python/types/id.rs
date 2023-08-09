use super::*;
use crate::macros::*;
use pyo3::{PyAny, PyObject};
use std::{
    collections::HashSet,
    ops::{Deref, DerefMut},
};

/// Wrapper all subclasses of around <https://docs.blender.org/api/latest/bpy.types.ID.html#bpy.types.ID.name>
pub trait ID: Deref<Target = PyObject> + DerefMut<Target = PyObject> + pyo3::ToPyObject {
    bind_python! {
        { self.asset_data => asset_data(&self, py: Python) -> Result<&PyAny> }
        { self.is_embedded_data => is_embedded_data(&self, py: Python) -> Result<bool> }
        { self.is_evaluated => is_evaluated(&self, py: Python) -> Result<bool> }
        { self.is_library_indirect => is_library_indirect(&self, py: Python) -> Result<bool> }
        { self.is_missing => is_missing(&self, py: Python) -> Result<bool> }
        { self.is_runtime_data => is_runtime_data(&self, py: Python) -> Result<bool> }
        { self.is_runtime_data = set_is_runtime_data(&mut self, py: Python, value: bool) }
        { self.library => library(&self, py: Python) -> Result<&PyAny> }
        { self.library_weak_reference => library_weak_reference(&self, py: Python) -> Result<&PyAny> }
        { self.name => name(&self, py: Python) -> Result<String> }
        { self.name = set_name(&mut self, py: Python, value: &str) }
        { self.name_full => name_full(&self, py: Python) -> Result<String> }
        // { self.original => original(&self, py: Python) -> Result<Self> }
        { self.override_library => override_library(&self, py: Python) -> Result<&PyAny> }
        { self.preview => preview(&self, py: Python) -> Result<&PyAny> }
        { self.tag => tag(&self, py: Python) -> Result<bool> }
        { self.tag = set_tag(&mut self, py: Python, value: bool) }
        { self.use_extra_user => use_extra_user(&self, py: Python) -> Result<bool> }
        { self.use_extra_user = set_use_extra_user(&mut self, py: Python, value: bool) }
        { self.use_fake_user => use_fake_user(&self, py: Python) -> Result<bool> }
        { self.use_fake_user = set_use_fake_user(&mut self, py: Python, value: bool) }
        { self.users => users(&self, py: Python) -> Result<u32> }
        { self.evaluated_get() => evaluated_get(&self, py: Python, depsgraph: &PyAny) -> Result<&PyAny> }
        { self.copy() => copy(&self, py: Python) -> Result<&PyAny> }
        { self.asset_mark() => asset_mark(&self, py: Python) }
        { self.asset_clear() => asset_clear(&self, py: Python) }
        { self.asset_generate_preview() => asset_generate_preview(&self, py: Python) }
        { self.override_create() => override_create(&self, py: Python, remap_local_usages: bool) -> Result<&PyAny> }
        { self.override_hierarchy_create() => override_hierarchy_create(&self, py: Python, scene: Scene, view_layer: ViewLayer, reference: Option<impl ID>, do_fully_editable: bool) -> Result<&PyAny> }
        { self.override_template_create() => override_template_create(&self, py: Python)}
        { self.user_clear() => user_clear(&self, py: Python)}
        { self.user_remap() => user_remap(&self, py: Python, new_id: impl ID) }
        { self.make_local() => make_local(&self, py: Python, clear_proxy: bool) -> Result<&PyAny> }
        { self.user_of_id() => user_of_id(&self, py: Python, id: impl ID) -> Result<u32> }
        { self.animation_data_create() => animation_data_create(&self, py: Python) -> Result<&PyAny> }
        { self.animation_data_clear() => animation_data_clear(&self, py: Python) }
        { self.update_tag() => update_tag(&self, py: Python, refresh: HashSet<String>) }
        { self.preview_ensure() => preview_ensure(&self, py: Python) -> Result<&PyAny> }

    }
}
