use pyo3::prelude::*;
use simforge::env::*;

pub(crate) fn register_module(py: Python, parent_module: &PyModule) -> PyResult<()> {
    let module = crate::utils::new_submodule(py, parent_module, module_path!())?;
    module.add_function(wrap_pyfunction!(test, module)?)?;
    Ok(())
}

#[pyfunction]
pub(crate) fn test(x: usize, y: usize) -> PyResult<String> {
    Ok("Hello, world!".to_string())
}
