//! <https://docs.blender.org/api/latest/bpy.utils.html>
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

    bind_python! {
        { bpy.utils.register_class() => pub register_class(py: Python, cls: &'py PyAny) }
        { bpy.utils.unregister_class() => pub unregister_class(py: Python, cls: &'py PyAny) }
        { bpy.utils.manual_map() => pub manual_map(py: Python) -> Result<&'py PyAny> }
        { bpy.utils.register_manual_map() => pub register_manual_map(py: Python, manual_hook: &'py PyAny) }
        { bpy.utils.unregister_manual_map() => pub unregister_manual_map(py: Python, manual_hook: &'py PyAny) }
        { bpy.utils.register_classes_factory() => pub register_classes_factory(py: Python, classes: &'py PyAny) }
        { bpy.utils.register_submodule_factory() => pub register_submodule_factory(py: Python, module_name: &str, submodule_names: Vec<&str>) -> Result<(&'py PyAny, &'py PyAny)> }
        { bpy.utils.register_tool() => pub register_tool(py: Python, tool_cls: &'py PyAny, separator: bool, group: bool) }
        { bpy.utils.unregister_tool() => pub unregister_tool(py: Python, tool_cls: &'py PyAny) }
        { bpy.utils.blend_paths() => pub blend_paths(py: Python) -> Result<Vec<PathBuf>> }
        { bpy.utils.resource_path() => pub resource_path(py: Python, r#type: &str) -> Result<PathBuf> }
        { bpy.utils.user_resource() => pub user_resource(py: Python, resource_type: &str) -> Result<PathBuf> }
        { bpy.utils.system_resource() => pub system_resource(py: Python, r#type: &str) -> Result<PathBuf> }
        { bpy.utils.is_path_builtin() => pub is_path_builtin(py: Python, path: &Path) -> Result<bool> }
        { bpy.utils.modules_from_path() => pub modules_from_path(py: Python, path: &Path) -> Result<Vec<&'py PyAny>> }
        { bpy.utils.load_scripts() => pub load_scripts(py: Python, reload_scripts: bool, refresh_scripts: bool) }
        { bpy.utils.script_paths() => pub script_paths(py: Python) -> Result<Vec<PathBuf>> }
        { bpy.utils.script_path_user() => pub script_path_user(py: Python) -> Result<Vec<PathBuf>> }
        { bpy.utils.script_paths_pref() => pub script_paths_pref(py: Python) -> Result<Vec<PathBuf>> }
        { bpy.utils.refresh_script_paths() => pub refresh_script_paths(py: Python) }
        { bpy.utils.execfile() => pub execfile(py: Python, filepath: &Path, r#mod: &'py PyAny) -> Result<&'py PyAny> }
    }
}
