use pyo3::PyErr;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum SimforgeError {
    #[error("Export error: {0}")]
    ExportError(String),
    #[error("Conversion error: {0}")]
    ConversionError(String),
    #[error("Python error: {0}")]
    PyError(#[from] PyErr),
}

pub type Result<T> = std::result::Result<T, SimforgeError>;
