use pyo3::prelude::*;

pub(crate) fn register_module(py: Python, parent_module: &PyModule) -> PyResult<()> {
    let module = crate::utils::new_submodule(py, parent_module, module_path!())?;
    module.add_function(wrap_pyfunction!(hello_world, module)?)?;
    module.add_class::<PegInHoleEnvironment>()?;
    Ok(())
}

#[pyfunction]
pub(crate) fn hello_world(x: usize, y: usize) -> PyResult<String> {
    Ok("Hello, world!".to_string())
}

#[pyclass]
pub(crate) struct PegInHoleEnvironment {}

impl PegInHoleEnvironment {
    pub(crate) fn hello_world(x: usize, y: usize) -> PyResult<String> {
        Ok("Hello, world!".to_string())
    }
}
