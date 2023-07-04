//! Python module of SimForge.
#![cfg(feature = "python")]
#![allow(unused)]

use pyo3::prelude::*;

pub mod env;
mod runtime;
mod utils;

/// SimForge is a framework for the procedural generation of simulation environments suitable for
/// robot learning.
#[pymodule]
fn simforge(py: Python, module: &PyModule) -> PyResult<()> {
    // env::register_module(py, module)?;
    // runtime::register_module(py, module)?;
    module.add_wrapped(pyo3::wrap_pymodule!(runtime::runtime))?;
    Ok(())
}
