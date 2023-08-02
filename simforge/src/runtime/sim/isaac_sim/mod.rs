use super::{Runtime, SimRuntime};
use crate::error::Result;
use crate::macros::*;
use pyo3::{
    intern,
    types::{PyAny, PyDict, PyList, PyModule},
    Py, PyObject, Python,
};

pub mod cfg;
pub mod utils;

pub use cfg::{IsaacSimConfig, IsaacSimConfigBuilder, IsaacSimRenderer};

pub struct IsaacSimRuntime {
    simulation_app: PyObject,
}

impl IsaacSimRuntime {
    pub fn new(launch_config: IsaacSimConfig) -> Result<Self> {
        Self::fix_empty_sys_argv()?;
        let simulation_app = Python::with_gil(|py| -> Result<PyObject> {
            let launch_config: Py<PyDict> = launch_config.into();
            Ok(Self::SimulationApp(launch_config.as_ref(py))?)
        })?;
        Ok(Self { simulation_app })
    }

    /// This function prevents argparse error during `SimulationApp.__init__()` call
    /// when `sys.argv` is empty.
    ///
    /// TODO: Check if this is still needed for the next Isaac Sim 2023 release (with python 3.10)
    fn fix_empty_sys_argv() -> Result<()> {
        Python::with_gil(|py| -> Result<()> {
            let argv: &PyList = PyModule::import(py, intern!(py, "sys"))?
                .getattr(intern!(py, "argv"))?
                .extract()?;
            if argv.is_empty() {
                argv.append(intern!(py, ""))?;
            }
            Ok(())
        })
    }

    bind_python! {
        #[allow(non_snake_case)]
        [omni.isaac.kit].SimulationApp() => SimulationApp(launch_config: &PyDict) -> Result<PyObject>
    }
}

impl Default for IsaacSimRuntime {
    fn default() -> Self {
        Self::new(IsaacSimConfig::default())
    }
}

impl Drop for IsaacSimRuntime {
    fn drop(&mut self) {
        Python::with_gil(|py| {
            self.simulation_app
                .as_ref(py)
                .call_method0(intern!(py, "close"))
                .unwrap();
        });
    }
}

impl Runtime for IsaacSimRuntime {}

impl SimRuntime for IsaacSimRuntime {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_python_version() -> Result<()> {
        const REQUIRED_PYTHON_VERSION: (u8, u8) = (3, 7);
        Python::with_gil(|py| {
            let py_version = py.version_info();
            assert!(
                py_version == REQUIRED_PYTHON_VERSION,
                "The Python module of Isaac Sim (`omni.isaac.*`) requires Python {}.{} but the current version is {}.{}",
                REQUIRED_PYTHON_VERSION.0,
                REQUIRED_PYTHON_VERSION.1,
                py_version.major,
                py_version.minor
            );
        });
        Ok(())
    }

    #[test]
    fn app_headless() -> Result<()> {
        let _ = IsaacSimRuntime::new(IsaacSimConfigBuilder::default().headless(true).build()?)?;
        Ok(())
    }
}
