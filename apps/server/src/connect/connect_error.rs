use crate::multirepo::multirepo_error::MultirepoError;
use crate::programs::program_error::ProgramError;
use crate::session::session_error::SessionError;
use crate::setup::setup_error::SetupError;
use crate::workspace::workspace_error::WorkspaceError;

/// Why a repository can't be connected, each said to the owner.
#[derive(Debug, thiserror::Error)]
pub enum ConnectError {
    #[error("nothing can be done in it: {0}")]
    Unusable(String),
    #[error("you called it off")]
    CalledOff,
    #[error("{0}")]
    Clone(&'static str),
    #[error("it has no commit yet. Push a first one, then connect it")]
    Empty,
    #[error("the office's folder can't be read: {0}")]
    Unreadable(String),
    #[error("{0}")]
    Files(#[from] std::io::Error),
    #[error("git couldn't add it. The office's log says why")]
    Program(#[from] ProgramError),
    #[error(transparent)]
    Workspace(#[from] WorkspaceError),
    #[error(transparent)]
    Session(#[from] SessionError),
    #[error(transparent)]
    Settings(#[from] SetupError),
    #[error(transparent)]
    Home(#[from] MultirepoError),
    #[error(
        "{cause}. Putting everything back stopped too: {problem}. Start the office again, which puts back the rest"
    )]
    NotPutBack {
        cause: Box<ConnectError>,
        problem: std::io::Error,
    },
}
