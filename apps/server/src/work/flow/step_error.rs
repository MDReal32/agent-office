use crate::work::repository::repository_error::RepositoryError;

/// Why a step didn't get its task on.
#[derive(Debug, thiserror::Error)]
pub enum StepError {
    /// The agent's work can't be taken; what to put right goes back to it.
    #[error("{}", .0.join(" "))]
    Agent(Vec<String>),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
    #[error(transparent)]
    Store(#[from] rusqlite::Error),
    /// Something other than the task is in the way, and may pass.
    #[error("{0}")]
    Unavailable(String),
    /// Only the owner can go on from here.
    #[error("{0}")]
    Blocked(String),
}
