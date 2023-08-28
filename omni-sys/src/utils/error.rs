use thiserror::Error;

#[derive(Error, Debug)]
pub enum IsaacSimSysError {
    #[error("Dependency error: {0}")]
    DependencyError(String),

    #[error("Initialization error: {0}")]
    InitializationError(String),

    #[error("Type error: {0}")]
    TypeError(String),

    #[error("Value error: {0}")]
    ValueError(String),
}
