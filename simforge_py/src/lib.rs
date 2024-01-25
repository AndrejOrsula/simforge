//! Python module of `SimForge`.
#![cfg(feature = "python")]
#![allow(unused)]

use pyo3::prelude::*;

pub mod assembly;
mod utils;

/// SimForge is a framework for the procedural generation of simulation environments suitable for
/// robot learning.
#[pymodule]
fn simforge(py: Python, module: &PyModule) -> PyResult<()> {
    assembly::register_module(py, module)?;
    Ok(())
}
