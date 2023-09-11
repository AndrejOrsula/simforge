/// Result wrapper for `UsdError`.
pub type UsdResult<T> = std::result::Result<T, crate::UsdError>;

/// Crate-local alias for `UsdResult`.
pub(crate) type Result<T> = UsdResult<T>;
