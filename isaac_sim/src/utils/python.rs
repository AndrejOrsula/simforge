use crate::{result::Result, IsaacSimError};
use pyo3::{
    intern,
    types::{PyDict, PyList, PyModule},
    Python,
};
use std::{fs::read_to_string, path::Path};

/// This function prevents argparse error during `SimulationApp.__init__()` call
/// when `sys.argv` is empty.
/// TODO: Check if this is still needed for the next Isaac Sim 2023 release (with python 3.10)
pub(crate) fn ensure_non_empty_argv() -> Result<()> {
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

// /// Run Python code that uses the Python API of Blender (`bpy`).
// ///
// /// Code from a Python script can either be included at compile time using the
// /// `std::include_str!` macro or at runtime using `std::fs::read_to_string` function.
// ///
// /// # Examples
// ///
// /// ```
// /// use blr::utils::python::run_bpy_code;
// /// use pyo3::Python;
// ///
// /// Python::with_gil(|py| {
// ///    run_bpy_code(py, "print(f'Blender version: {bpy.app.version}')").unwrap();
// /// });
// /// ```
// ///
// /// ```no_compile
// /// use blr::utils::python::run_bpy_code;
// /// use pyo3::Python;
// ///
// /// let code = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/python/test.py"));
// ///
// /// Python::with_gil(|py| {
// ///   run_bpy_code(py, code).unwrap();
// /// });
// /// ```
// pub fn run_bpy_code(py: Python, code: &str) -> Result<()> {
//     // Ensure that `bpy` module is in globals
//     let globals = PyDict::new(py);
//     globals.set_item("bpy", PyModule::import(py, "bpy")?)?;

//     // Run the code
//     py.run(code, Some(globals), None)?;

//     Ok(())
// }

// /// Run a Python script that uses the Python API of Blender (`bpy`).
// ///
// /// The script is read from the given file path at runtime.
// ///
// /// # Examples
// ///
// /// ```no_run
// /// use blr::utils::python::run_bpy_script;
// /// use pyo3::Python;
// ///
// /// Python::with_gil(|py| {
// ///    run_bpy_script(py, &"test.py").unwrap();
// /// });
// /// ```
// pub fn run_bpy_script(py: Python, filepath: &impl AsRef<Path>) -> Result<()> {
//     let filepath = filepath.as_ref();
//     if !filepath.is_file() {
//         return Err(IsaacSimError::ValueError(format!(
//             "Filepath '{}' does not point to a valid file.",
//             filepath.display()
//         )));
//     }

//     run_bpy_code(py, &read_to_string(filepath)?)
// }
