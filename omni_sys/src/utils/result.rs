/// Result wrapper for `OmniError`.
pub type OmniResult<T> = std::result::Result<T, crate::OmniError>;

/// Crate-local alias for `OmniResult`.
pub(crate) type Result<T> = OmniResult<T>;
