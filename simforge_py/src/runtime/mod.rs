use pyo3::prelude::*;
use simforge::runtime::*;

// pub(crate) fn register_module(py: Python, parent_module: &PyModule) -> PyResult<()> {
//     let module = crate::utils::new_submodule(
//         py,
//         parent_module,
//         module_path!(),
//     )?;
//     module.add_function(wrap_pyfunction!(test, module)?)?;
//     Ok(())
// }

// #[pymodule]
// pub(crate) fn register_module(py: Python, parent_module: &PyModule) -> PyResult<()> {
//     let module = crate::utils::new_submodule(
//         py,
//         parent_module,
//         module_path!(),
//     )?;
//     module.add_function(wrap_pyfunction!(test, module)?)?;
//     Ok(())
// }

#[pymodule]
pub fn runtime(py: Python, module: &PyModule) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(test, module)?)?;
    Ok(())
}

/// This is a comment to the test function
#[pyfunction]
pub(crate) fn test(x: usize, y: usize) -> PyResult<String> {
    Ok("Hello, world!".to_string())
}

// Try to use Frozen because: Frozen classes are likely to become the default thereby guiding the PyO3 ecosystem towards a more deliberate application of interior mutability. Eventually, this should enable further optimizations of PyO3's internals and avoid downstream code paying the cost of interior mutability when it is not actually required.
#[pyclass(frozen, subclass, get_all)]
struct FrozenCounter {
    value: i32,
}
