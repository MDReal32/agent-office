use std::time::Duration;

/// Why a message for the owner didn't go out.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SendError {
    /// The messenger can't be reached now.
    #[error("{0}")]
    Unreachable(String),
    /// The messenger takes nothing before this time is over.
    #[error("{reason}")]
    NotBefore { wait: Duration, reason: String },
    /// This message will never go out.
    #[error("{0}")]
    Refused(String),
}
