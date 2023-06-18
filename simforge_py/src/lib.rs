//! Python module of SimForge.
#![cfg(feature = "python")]
#![allow(unused)]

use pyo3::prelude::*;

#[pymodule]
fn simforge(py: Python, module: &PyModule) -> PyResult<()> {
    Ok(())
}
