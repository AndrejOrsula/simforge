#[derive(thiserror::Error, Debug)]
pub enum SimforgeError {
    #[error("Type error: {0}")]
    TypeError(String),
    #[error("Value error: {0}")]
    ValueError(String),
}
