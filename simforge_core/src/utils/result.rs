/// Result wrapper for `PyBindgenError`.
pub type SimforgeResult<T> = std::result::Result<T, super::error::SimforgeError>;

/// Crate-local alias for `SimforgeResult`.
pub(crate) type Result<T> = SimforgeResult<T>;
