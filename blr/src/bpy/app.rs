//! Bindings for [`bpy.app`](https://docs.blender.org/api/latest/bpy.app.html).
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

    bind_python! { bpy.app.binary_path => pub fn binary_path(py: Python) -> Result<PathBuf> }
    bind_python! { bpy.app.binary_path = pub fn set_binary_path(py: Python, path: &Path) }
    bind_python! { bpy.app.tempdir => pub fn tempdir(py: Python) -> Result<PathBuf> }
    bind_python! { bpy.app.background => pub fn background(py: Python) -> Result<bool> }
    bind_python! { bpy.app.factory_startup => pub fn factory_startup(py: Python) -> Result<bool> }
    bind_python! { bpy.app.version_cycle => pub fn version_cycle(py: Python) -> Result<String> }
    bind_python! { bpy.app.version_string => pub fn version_string(py: Python) -> Result<String> }
    bind_python! { bpy.app.version => pub fn version(py: Python) -> Result<[u8; 3]> }
    bind_python! { bpy.app.version_file => pub fn version_file(py: Python) -> Result<[u8; 3]> }
    bind_python! { bpy.app.build_options => pub fn build_options(py: Python) -> Result<&PyAny> }
}
