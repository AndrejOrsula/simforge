use crate::env::peg_in_hole_parallel;
use gymnasium::sys as gymnasium;
use pyo3::prelude::*;

#[pymodule]
pub fn simforge(_py: Python<'_>, foo_module: &PyModule) -> PyResult<()> {
    // foo_module.add_class::<PyPegInHoleEnv>()?;
    foo_module.add_class::<PyPegInHoleEnvParallel>()?;
    Ok(())
}

// use crate::env::_peg_in_hole;
// // TODO: Deprecate
// #[pyclass]
// pub struct PyPegInHoleEnv(_peg_in_hole::PegInHoleEnv);

// #[pymethods]
// impl PyPegInHoleEnv {
//     #[new]
//     pub fn py_new(mesh_dir: std::path::PathBuf, n_envs: usize, render: bool) -> PyResult<Self> {
//         Ok(Self(_peg_in_hole::PegInHoleEnv::new(
//             mesh_dir, n_envs, render,
//         )))
//     }

//     #[getter]
//     pub fn observation_space(&self) -> pyo3::PyResult<pyo3::Py<gymnasium::Space>> {
//         Ok(self.0.observation_space.clone())
//     }

//     #[getter]
//     pub fn action_space(&self) -> pyo3::PyResult<pyo3::Py<gymnasium::Space>> {
//         Ok(self.0.action_space.clone())
//     }

//     pub fn step(
//         &mut self,
//         target_vel: _peg_in_hole::ActionSpace,
//     ) -> (
//         [f32; 18],
//         f32,
//         bool,
//         bool,
//         std::collections::HashMap<String, String>,
//     ) {
//         self.0.step(target_vel)
//     }

//     pub fn reset(
//         &mut self,
//     ) -> (
//         _peg_in_hole::ObservationSpace,
//         std::collections::HashMap<String, String>,
//     ) {
//         self.0.reset()
//     }

//     pub fn start_timeline(&mut self) {
//         self.0.start_timeline()
//     }

//     pub fn is_running(&mut self) -> bool {
//         self.0.is_running()
//     }

//     pub fn is_playing(&mut self) -> bool {
//         self.0.is_playing()
//     }
// }

#[pyclass]
pub struct PyPegInHoleEnvParallel(peg_in_hole_parallel::PegInHoleEnvParallel);

#[pymethods]
impl PyPegInHoleEnvParallel {
    #[new]
    pub fn py_new(
        mesh_dir: std::path::PathBuf,
        n_envs: usize,
        render: bool,
        curriculum_active: bool,
    ) -> PyResult<Self> {
        Ok(Self(peg_in_hole_parallel::PegInHoleEnvParallel::new(
            mesh_dir,
            n_envs,
            render,
            curriculum_active,
        )))
    }

    #[getter]
    pub fn observation_space(&self) -> pyo3::PyResult<pyo3::Py<gymnasium::Space>> {
        Ok(self.0.observation_space.clone())
    }

    #[getter]
    pub fn action_space(&self) -> pyo3::PyResult<pyo3::Py<gymnasium::Space>> {
        Ok(self.0.action_space.clone())
    }

    #[getter]
    pub fn n_envs(&self) -> pyo3::PyResult<usize> {
        Ok(self.0.n_envs)
    }

    pub fn update(&mut self) {
        self.0.update()
    }

    pub fn step(
        &mut self,
        action: Vec<peg_in_hole_parallel::ActionSpace>,
    ) -> Vec<peg_in_hole_parallel::StepReturnType> {
        self.0.step(&action)
    }

    pub fn step_envs(
        &mut self,
        action: Vec<peg_in_hole_parallel::ActionSpace>,
        envs_to_process: Vec<usize>,
    ) -> Vec<peg_in_hole_parallel::StepReturnType> {
        self.0.step_envs(&action, &envs_to_process)
    }

    pub fn reset(
        &mut self,
    ) -> Vec<(
        peg_in_hole_parallel::ObservationSpaceStacked,
        peg_in_hole_parallel::InfoType,
    )> {
        self.0.reset()
    }

    pub fn reset_envs(
        &mut self,
        envs_to_process: Vec<usize>,
    ) -> Vec<(
        peg_in_hole_parallel::ObservationSpaceStacked,
        peg_in_hole_parallel::InfoType,
    )> {
        self.0.reset_envs(&envs_to_process)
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
