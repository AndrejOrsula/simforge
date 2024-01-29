use crate::env::peg_in_hole::*;
use gymnasium::sys as gymnasium;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

#[pymodule]
pub fn simforge(_py: Python<'_>, foo_module: &PyModule) -> PyResult<()> {
    foo_module.add_class::<PyPegInHoleEnv>()?;
    Ok(())
}

#[pyclass]
pub struct PyPegInHoleEnv(PegInHoleEnv);

#[pymethods]
impl PyPegInHoleEnv {
    #[new]
    pub fn py_new(mesh_dir: std::path::PathBuf, n_envs: usize, render: bool) -> PyResult<Self> {
        Ok(Self(PegInHoleEnv::new(mesh_dir, n_envs, render)))
    }

    #[getter]
    pub fn observation_space(&self) -> pyo3::PyResult<pyo3::Py<gymnasium::Space>> {
        Ok(self.0.observation_space.clone())
    }

    #[getter]
    pub fn action_space(&self) -> pyo3::PyResult<pyo3::Py<gymnasium::Space>> {
        Ok(self.0.action_space.clone())
    }

    pub fn step(
        &mut self,
        target_vel: [f32; 6],
    ) -> (
        [f32; 18],
        f32,
        bool,
        bool,
        std::collections::HashMap<String, String>,
    ) {
        self.0.step(target_vel)
    }

    pub fn reset(&mut self) -> (ObservationSpace, std::collections::HashMap<String, String>) {
        self.0.reset()
    }

    pub fn start_timeline(&mut self) {
        self.0.start_timeline()
    }

    pub fn is_running(&mut self) -> bool {
        self.0.is_running()
    }

    pub fn is_playing(&mut self) -> bool {
        self.0.is_playing()
    }
}
