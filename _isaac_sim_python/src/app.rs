use crate::{omni, result::Result, utils::python::ensure_non_empty_argv, SimulationConfig};
use derive_more::{Deref, DerefMut, Display};
use pyo3::{
    intern,
    types::{PyDict, PyList, PyModule},
    Py, PyAny, PyObject, Python, ToPyObject,
};
use pyo3_macros_more::bind_python;

#[repr(transparent)]
#[derive(Clone, Debug, Deref, DerefMut, Display)]
pub struct SimulationApp(PyObject);

impl SimulationApp {
    pub fn new(launch_config: SimulationConfig) -> Result<Self> {
        ensure_non_empty_argv()?;
        Python::with_gil(|py| {
            let launch_config: Py<PyDict> = launch_config.into();
            Ok(omni::isaac::kit::with_gil::SimulationApp(
                py,
                launch_config.as_ref(py),
            )?)
        })
    }

    bind_python! { self.app => fn app<'py>(&'py self, py: Python<'py>) -> Result<&'py PyAny> } // omni.kit.app._app.IApp> }
    bind_python! { self.context => fn context<'py>(&'py self, py: Python<'py>) -> Result<&'py PyAny> } // omni.usd._usd.UsdContext> }
    bind_python! { self.close() => fn close(&self, py: Python) }
    bind_python! { self.is_exiting() => fn is_exiting(&self, py: Python) -> Result<bool> }
    bind_python! { self.is_running() => fn is_running(&self, py: Python) -> Result<bool> }
    bind_python! { self.reset_render_settings() => fn reset_render_settings(&self, py: Python) }
    bind_python! { self.set_setting() => fn set_setting(&self, py: Python, setting: &str, value: impl ToPyObject) }
    bind_python! { self.update() => fn update(&self, py: Python) }
}

impl Default for SimulationApp {
    fn default() -> Self {
        Self::new(SimulationConfig::default()).unwrap()
    }
}

impl Drop for SimulationApp {
    fn drop(&mut self) {
        Python::with_gil(|py| self.close(py)).expect("Failed to close the simulation app");
    }
}

impl From<pyo3::PyObject> for SimulationApp {
    fn from(value: pyo3::PyObject) -> Self {
        Self(value)
    }
}

impl From<&pyo3::PyAny> for SimulationApp {
    fn from(value: &pyo3::PyAny) -> Self {
        Self(value.into())
    }
}

impl pyo3::FromPyObject<'_> for SimulationApp {
    fn extract(value: &pyo3::PyAny) -> pyo3::PyResult<Self> {
        Ok(Self(value.into()))
    }
}

impl pyo3::ToPyObject for SimulationApp {
    fn to_object(&self, py: pyo3::Python<'_>) -> pyo3::PyObject {
        self.as_ref(py).to_object(py)
    }
}
