use thiserror::Error;

#[derive(Error, Debug)]
pub enum UsdError {
    #[error("Dependency error: {0}")]
    DependencyError(String),

    #[error("Initialization error: {0}")]
    InitializationError(String),

    #[error(transparent)]
    IoError(#[from] std::io::Error),

    #[error("Type error: {0}")]
    TypeError(String),

    #[error("Value error: {0}")]
    ValueError(String),
}

impl From<semver::Error> for UsdError {
    fn from(e: semver::Error) -> Self {
        UsdError::DependencyError(e.to_string())
    }
}
