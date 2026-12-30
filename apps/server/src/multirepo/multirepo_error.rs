use std::path::PathBuf;

use super::describe_end::describe_end;
use crate::database::database_error::DatabaseError;
use crate::launch::launch_error::LaunchError;
use crate::programs::program_error::ProgramError;
use crate::setup::setup_error::SetupError;
use crate::workspace::workspace_error::WorkspaceError;

/// Why `agent-office --multirepo` ended without an office, each said to the person who ran it.
#[derive(Debug, thiserror::Error)]
pub enum MultirepoError {
    #[error("`--multirepo` goes without a command: run `agent-office --multirepo`.")]
    WithCommand,
    #[error(
        "{} is neither empty nor a git repository, so it can't become an office home. Nothing was changed.",
        .0.display()
    )]
    NotARepository(PathBuf),
    #[error(
        "`--multirepo` has questions to ask about {}, and this isn't a terminal. Run it in one.",
        .0.display()
    )]
    NoTerminal(PathBuf),
    #[error("{} can't move into an office home: {reason}. Nothing was changed.", .root.display())]
    Unfit { root: PathBuf, reason: String },
    #[error("a repository is being moved or connected in {} right now. Try again in a moment.", .0.display())]
    Running(PathBuf),
    #[error("it was cut short")]
    CutShort,
    #[error("you stopped it")]
    Interrupted,
    #[error("You stopped it before anything was changed.")]
    NotAnswered,
    #[error("the agents didn't finish saving their work in time")]
    NeverSaved,
    #[error("{} isn't the same after the move:\n{difference}", .checkout.display())]
    Different { checkout: PathBuf, difference: String },
    #[error("something keeps writing into {}: {left}", .root.display())]
    Busy { root: PathBuf, left: String },
    #[error("the office's settings would read differently in the home")]
    ConfigChanged,
    #[error("{}\nEverything is back as it was.{office}", describe_end(.cause))]
    PutBack { cause: Box<MultirepoError>, office: String },
    #[error(
        "{}\nPutting everything back stopped too: {problem}\nNothing is lost: what has moved is in {} or in {}. Clear the way and run `agent-office --multirepo` again, which puts back the rest.",
        describe_end(.cause),
        .staging.display(),
        .repository.display()
    )]
    NotPutBack {
        cause: Box<MultirepoError>,
        problem: std::io::Error,
        staging: PathBuf,
        repository: PathBuf,
    },
    #[error("{0}")]
    Files(#[from] std::io::Error),
    #[error(transparent)]
    Program(#[from] ProgramError),
    #[error(transparent)]
    Workspace(#[from] WorkspaceError),
    #[error(transparent)]
    Launch(#[from] LaunchError),
    #[error(transparent)]
    Setup(#[from] SetupError),
    #[error(transparent)]
    Database(#[from] DatabaseError),
}

impl From<rusqlite::Error> for MultirepoError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Database(DatabaseError::from(error))
    }
}
