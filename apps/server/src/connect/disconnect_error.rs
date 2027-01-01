use std::path::PathBuf;

use super::connect_error::ConnectError;
use super::describe_move_failure::describe_move_failure;
use crate::multirepo::multirepo_error::MultirepoError;
use crate::programs::program_error::ProgramError;
use crate::setup::setup_error::SetupError;

/// Why a repository can't be taken out of the office, each said to the owner in plain words. What the system
/// said, with its full paths, is only in the office's log.
#[derive(Debug, thiserror::Error)]
pub enum DisconnectError {
    #[error("the office has no repository called {0}")]
    NotConnected(String),
    #[error("its folder can't be moved as it is: {0}")]
    Unmovable(&'static str),
    /// Both places are in the home, and said from there.
    #[error("{} couldn't be moved to {}: {}", .folder.display(), .kept.display(), describe_move_failure(.problem))]
    NotKept {
        folder: PathBuf,
        kept: PathBuf,
        #[source]
        problem: std::io::Error,
    },
    #[error("a file couldn't be read or changed. The office's log says why")]
    Files(#[from] std::io::Error),
    #[error("git couldn't take it out. The office's log says why")]
    Program(#[from] ProgramError),
    #[error("office.yml couldn't be read or changed. The office's log says why")]
    Settings(#[from] SetupError),
    #[error("another repository is being moved or connected in this home right now. Try again in a moment")]
    Busy,
    #[error("the home couldn't be set right. The office's log says why")]
    Home(#[source] MultirepoError),
    #[error("you called it off")]
    CalledOff,
    #[error("the office can't go on without it: {0}")]
    Office(#[from] ConnectError),
    #[error("{cause}. Putting everything back stopped too. Start the office again, which puts back the rest")]
    NotPutBack {
        cause: Box<DisconnectError>,
        problem: std::io::Error,
    },
}

impl From<MultirepoError> for DisconnectError {
    fn from(error: MultirepoError) -> Self {
        match error {
            MultirepoError::Running(_) => Self::Busy,
            MultirepoError::Files(error) => Self::Files(error),
            MultirepoError::Program(error) => Self::Program(error),
            error => Self::Home(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Error, ErrorKind};
    use std::path::PathBuf;

    use super::DisconnectError;
    use crate::multirepo::multirepo_error::MultirepoError;
    use crate::setup::setup_error::SetupError;

    fn denied() -> Error {
        Error::new(
            ErrorKind::PermissionDenied,
            "/private/tmp/home/office/repos/shop couldn't move: Permission denied (os error 13)",
        )
    }

    #[test]
    fn names_a_folder_that_couldnt_be_kept_from_the_home_and_says_why_in_plain_words() {
        let error = DisconnectError::NotKept {
            folder: PathBuf::from("repos/shop"),
            kept: PathBuf::from(".state/disconnected/shop-2"),
            problem: denied(),
        };

        assert_eq!(
            error.to_string(),
            "repos/shop couldn't be moved to .state/disconnected/shop-2: the office isn't allowed to change one of these folders"
        );
    }

    #[test]
    fn leaves_what_the_system_said_to_the_log() {
        let unwritable = SetupError::Write {
            file: PathBuf::from("/private/tmp/home/office.yml"),
            problem: "Permission denied (os error 13)".to_owned(),
        };
        let errors = [
            DisconnectError::Files(denied()),
            DisconnectError::Settings(unwritable),
            DisconnectError::from(MultirepoError::Files(denied())),
            DisconnectError::from(MultirepoError::Running(PathBuf::from("/private/tmp/home"))),
            DisconnectError::NotPutBack {
                cause: Box::new(DisconnectError::Files(denied())),
                problem: denied(),
            },
        ];

        for error in errors {
            let said = error.to_string();

            assert!(!said.contains("/private"), "{said}");
            assert!(!said.contains("Permission denied"), "{said}");
            assert!(!said.contains("os error"), "{said}");
        }
    }

    #[test]
    fn says_to_try_again_when_another_move_runs_in_the_home() {
        let error = DisconnectError::from(MultirepoError::Running(PathBuf::from("/private/tmp/home")));

        assert!(matches!(error, DisconnectError::Busy), "{error:?}");
        assert!(error.to_string().ends_with("Try again in a moment"), "{error}");
    }
}
