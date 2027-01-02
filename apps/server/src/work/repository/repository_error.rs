use crate::programs::program_error::ProgramError;

/// Why the office couldn't do its own part in a project's repository.
#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    #[error("{0}")]
    Program(#[from] ProgramError),
    #[error("{action}: {source}")]
    Files { action: String, source: std::io::Error },
    /// Only the owner can put it right.
    #[error("{0}")]
    Setup(String),
    #[error("the office never pushes to {0}")]
    Refused(String),
}
