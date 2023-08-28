/// Result wrapper for `IsaacSimSysError`.
pub type IsaacSimSysResult<T> = std::result::Result<T, crate::IsaacSimSysError>;

/// Crate-local alias for `IsaacSimSysResult`.
pub(crate) type Result<T> = IsaacSimSysResult<T>;
