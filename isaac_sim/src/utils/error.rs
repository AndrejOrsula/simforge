use thiserror::Error;

#[derive(Error, Debug)]
pub enum IsaacSimError {
    #[error(transparent)]
    BuilderUninitializedFieldError(#[from] derive_builder::UninitializedFieldError),

    #[error("Dependency error: {0}")]
    DependencyError(String),

    #[error(transparent)]
    IoError(#[from] std::io::Error),

    #[error(transparent)]
    PyError(#[from] pyo3::PyErr),

    #[error("Type error: {0}")]
    TypeError(String),

    #[error("Value error: {0}")]
    ValueError(String),

    #[error(transparent)]
    OmniError(#[from] omniverse::error::OmniError),
}

impl From<IsaacSimError> for pyo3::PyErr {
    fn from(e: IsaacSimError) -> Self {
        match e {
            IsaacSimError::BuilderUninitializedFieldError(e) => {
                pyo3::exceptions::PyValueError::new_err(e.to_string())
            }
            IsaacSimError::DependencyError(e) => pyo3::exceptions::PyImportError::new_err(e),
            IsaacSimError::IoError(e) => pyo3::exceptions::PyIOError::new_err(e),
            IsaacSimError::PyError(e) => e,
            IsaacSimError::TypeError(e) => pyo3::exceptions::PyTypeError::new_err(e),
            IsaacSimError::ValueError(e) => pyo3::exceptions::PyValueError::new_err(e),
            IsaacSimError::OmniError(e) => pyo3::exceptions::PyRuntimeError::new_err(e.to_string()),
        }
    }
}
