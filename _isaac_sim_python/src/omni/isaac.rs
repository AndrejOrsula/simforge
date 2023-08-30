//! Bindings for [`bpy.app`](https://docs.blender.org/api/latest/bpy.app.html).
use super::*;

bind_python! {}

pub mod with_gil {
    use super::*;

    bind_python! {}
}

pub mod kit {
    use super::*;

    bind_python! {}

    pub mod with_gil {
        use super::*;

        bind_python! { [omni.isaac.kit].SimulationApp() => pub fn SimulationApp(py: Python, launch_config: &PyDict) -> Result<SimulationApp> }
    }
}
