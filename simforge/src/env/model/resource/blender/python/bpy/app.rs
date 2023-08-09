//! <https://docs.blender.org/api/latest/bpy.app.html>
use super::*;

bind_python! {
    { with_gil::binary_path as pub binary_path() -> Result<PathBuf> }
    { with_gil::set_binary_path as pub set_binary_path(path: &Path) }
    { with_gil::tempdir as pub tempdir() -> Result<PathBuf> }
    { with_gil::background as pub background() -> Result<bool> }
    { with_gil::factory_startup as pub factory_startup() -> Result<bool> }
    { with_gil::version_cycle as pub version_cycle() -> Result<String> }
    { with_gil::version_string as pub version_string() -> Result<String> }
    { with_gil::version as pub version() -> Result<[u8; 3]> }
    { with_gil::version_file as pub version_file() -> Result<[u8; 3]> }
    { with_gil::build_options as pub build_options() -> Result<PyObject> }
}

pub mod with_gil {
    use super::*;

    bind_python! {
        { bpy.app.binary_path => pub binary_path(py: Python) -> Result<PathBuf> }
        { bpy.app.binary_path = pub set_binary_path(py: Python, path: &Path) }
        { bpy.app.tempdir => pub tempdir(py: Python) -> Result<PathBuf> }
        { bpy.app.background => pub background(py: Python) -> Result<bool> }
        { bpy.app.factory_startup => pub factory_startup(py: Python) -> Result<bool> }
        { bpy.app.version_cycle => pub version_cycle(py: Python) -> Result<String> }
        { bpy.app.version_string => pub version_string(py: Python) -> Result<String> }
        { bpy.app.version => pub version(py: Python) -> Result<[u8; 3]> }
        { bpy.app.version_file => pub version_file(py: Python) -> Result<[u8; 3]> }
        { bpy.app.build_options => pub build_options(py: Python) -> Result<&PyAny> }
    }
}
