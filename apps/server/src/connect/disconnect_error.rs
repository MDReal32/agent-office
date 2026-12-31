use crate::multirepo::multirepo_error::MultirepoError;
use crate::programs::program_error::ProgramError;
use crate::setup::setup_error::SetupError;

/// Why a repository can't be taken out of the office, each said to the owner.
#[derive(Debug, thiserror::Error)]
pub enum DisconnectError {
    #[error("the office has no repository called {0}")]
    NotConnected(String),
    #[error("its folder can't be moved as it is: {0}")]
    Unmovable(&'static str),
    #[error("{0}")]
    Files(#[from] std::io::Error),
    #[error("git couldn't take it out. The office's log says why")]
    Program(#[from] ProgramError),
    #[error(transparent)]
    Settings(#[from] SetupError),
    #[error(transparent)]
    Home(#[from] MultirepoError),
}
