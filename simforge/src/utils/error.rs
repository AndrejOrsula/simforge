use thiserror::Error;

pub type Result<T> = std::result::Result<T, SimforgeError>;

#[derive(Error, Debug)]
pub enum SimforgeError {
    #[error("Type error: {0}")]
    TypeError(String),
    #[error("Value error: {0}")]
    ValueError(String),
    #[error("Dependency error: {0}")]
    DependencyError(String),
    #[error(transparent)]
    PyError(#[from] pyo3::PyErr),
    #[error(transparent)]
    BuilderUninitializedFieldError(#[from] derive_builder::UninitializedFieldError),
}
