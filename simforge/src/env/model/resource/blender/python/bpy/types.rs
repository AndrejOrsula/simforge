//! <https://docs.blender.org/api/latest/bpy.types.html>
use super::*;

bind_python! {}

pub mod with_gil {
    use super::*;

    bind_python! {}
}

#[allow(non_snake_case)]
pub mod BlendDataMeshes {
    use super::*;

    bind_python! {
        { with_gil::new as pub new(name: &str) -> Result<PyObject> }
    }

    pub mod with_gil {
        use super::*;

        bind_python! {
            { bpy.types.BlendDataMeshes.new() => pub new(py: Python, name: &str) -> Result<&'py PyAny> }
        }
    }
}
