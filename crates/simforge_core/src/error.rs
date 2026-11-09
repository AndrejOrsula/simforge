//! Core error and result types.

use std::{io, result};

use thiserror::Error as ThisError;

/// Errors returned by portable validation and generation contracts.
#[must_use]
#[non_exhaustive]
#[derive(Debug, ThisError)]
pub enum Error {
    /// Recipe structure, values, or configured limits are invalid.
    #[error("invalid recipe: {0}")]
    InvalidRecipe(String),
    /// The requested operation is valid structurally but unsupported here.
    #[error("unsupported: {0}")]
    Unsupported(String),
    /// A backend could not complete its operation.
    #[error("backend error: {0}")]
    Backend(String),
    /// A cached result failed validation or cache I/O.
    #[error("cache error: {0}")]
    Cache(String),
    /// Cooperative cancellation was observed.
    #[error("operation cancelled")]
    Cancelled,
    /// An underlying filesystem operation failed.
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
    /// JSON encoding or decoding failed.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    /// Portable graph validation failed.
    #[error("graph error: {0}")]
    Graph(#[from] simforge_graph::GraphError),
}

/// Result type used by the core contracts, defaulting to [`Error`].
pub type Result<T, E = Error> = result::Result<T, E>;
