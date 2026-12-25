use std::time::Duration;

/// Why Discord didn't take something.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SendError {
    /// Discord can't be reached now.
    #[error("{0}")]
    Unreachable(String),
    /// Discord takes nothing before this time is over.
    #[error("{reason}")]
    NotBefore { wait: Duration, reason: String },
    /// The bot may not do it, until somebody changes what it may.
    #[error("{0}")]
    Forbidden(String),
    /// It will never be taken.
    #[error("{0}")]
    Refused(String),
    /// The message it is about was deleted.
    #[error("the message is gone")]
    Gone,
}

impl From<rusqlite::Error> for SendError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Unreachable(error.to_string())
    }
}
