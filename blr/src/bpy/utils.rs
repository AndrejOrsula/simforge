//! Bindings for [`bpy.utils`](https://docs.blender.org/api/latest/bpy.utils.html).
use super::*;

bind_python! {
    { with_gil::manual_map as pub manual_map() -> Result<PyObject> }
    { with_gil::blend_paths as pub blend_paths() -> Result<Vec<PathBuf>> }
    { with_gil::resource_path as pub resource_path(r#type: &str) -> Result<PathBuf> }
    { with_gil::user_resource as pub user_resource(resource_type: &str) -> Result<PathBuf> }
    { with_gil::system_resource as pub system_resource(r#type: &str) -> Result<PathBuf> }
    { with_gil::is_path_builtin as pub is_path_builtin(path: &Path) -> Result<bool> }
    { with_gil::modules_from_path as pub modules_from_path(path: &Path) -> Result<Vec<PyObject>> }
    { with_gil::load_scripts as pub load_scripts(reload_scripts: bool, refresh_scripts: bool) }
    { with_gil::script_paths as pub script_paths() -> Result<Vec<PathBuf>> }
    { with_gil::script_path_user as pub script_path_user() -> Result<Vec<PathBuf>> }
    { with_gil::script_paths_pref as pub script_paths_pref() -> Result<Vec<PathBuf>> }
    { with_gil::refresh_script_paths as pub refresh_script_paths() }
}

pub mod with_gil {
    use super::*;

    bind_python! { bpy.utils.register_class() => pub fn register_class(py: Python, cls: &PyAny) }
    bind_python! { bpy.utils.unregister_class() => pub fn unregister_class(py: Python, cls: &PyAny) }
    bind_python! { bpy.utils.manual_map() => pub fn manual_map(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.utils.register_manual_map() => pub fn register_manual_map(py: Python, manual_hook: &PyAny) }
    bind_python! { bpy.utils.unregister_manual_map() => pub fn unregister_manual_map(py: Python, manual_hook: &PyAny) }
    bind_python! { bpy.utils.register_classes_factory() => pub fn register_classes_factory(py: Python, classes: &PyAny) }
    bind_python! { bpy.utils.register_submodule_factory() => pub fn register_submodule_factory<'py>(py: Python<'py>, module_name: &str, submodule_names: Vec<&str>) -> Result<(&'py PyAny, &'py PyAny)> }
    bind_python! { bpy.utils.register_tool() => pub fn register_tool(py: Python, tool_cls: &PyAny, separator: bool, group: bool) }
    bind_python! { bpy.utils.unregister_tool() => pub fn unregister_tool(py: Python, tool_cls: &PyAny) }
    bind_python! { bpy.utils.blend_paths() => pub fn blend_paths(py: Python) -> Result<Vec<PathBuf>> }
    bind_python! { bpy.utils.resource_path() => pub fn resource_path(py: Python, r#type: &str) -> Result<PathBuf> }
    bind_python! { bpy.utils.user_resource() => pub fn user_resource(py: Python, resource_type: &str) -> Result<PathBuf> }
    bind_python! { bpy.utils.system_resource() => pub fn system_resource(py: Python, r#type: &str) -> Result<PathBuf> }
    bind_python! { bpy.utils.is_path_builtin() => pub fn is_path_builtin(py: Python, path: &Path) -> Result<bool> }
    bind_python! { bpy.utils.modules_from_path() => pub fn modules_from_path<'py>(py: Python<'py>, path: &Path) -> Result<Vec<&'py PyAny>> }
    bind_python! { bpy.utils.load_scripts() => pub fn load_scripts(py: Python, reload_scripts: bool, refresh_scripts: bool) }
    bind_python! { bpy.utils.script_paths() => pub fn script_paths(py: Python) -> Result<Vec<PathBuf>> }
    bind_python! { bpy.utils.script_path_user() => pub fn script_path_user(py: Python) -> Result<Vec<PathBuf>> }
    bind_python! { bpy.utils.script_paths_pref() => pub fn script_paths_pref(py: Python) -> Result<Vec<PathBuf>> }
    bind_python! { bpy.utils.refresh_script_paths() => pub fn refresh_script_paths(py: Python) }
    bind_python! { bpy.utils.execfile() => pub fn execfile<'py>(py: Python<'py>, filepath: &Path, r#mod: &'py PyAny) -> Result<&'py PyAny> }
}
