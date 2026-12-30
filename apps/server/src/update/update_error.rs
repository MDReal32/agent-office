use crate::programs::program_error::ProgramError;
use crate::work::repository::repository_error::RepositoryError;

/// Why the office can't get its newest version.
#[derive(Debug, thiserror::Error)]
pub enum UpdateError {
    #[error(transparent)]
    Repository(#[from] RepositoryError),
    #[error("the build failed: {0}")]
    Build(ProgramError),
    #[error("the build took too long")]
    Overdue,
    #[error("the build made no program at {0}")]
    NoExecutable(String),
    #[error("the program that was built doesn't say it is of commit {0}")]
    OtherVersion(String),
    #[error("a file of the update can't be used: {0}")]
    Files(#[from] std::io::Error),
    #[error("the office's database: {0}")]
    Database(#[from] rusqlite::Error),
}
