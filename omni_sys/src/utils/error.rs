use thiserror::Error;

#[derive(Error, Debug)]
pub enum OmniError {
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

impl From<semver::Error> for OmniError {
    fn from(e: semver::Error) -> Self {
        OmniError::DependencyError(e.to_string())
    }
}
