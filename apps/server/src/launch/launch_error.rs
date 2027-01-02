use std::path::PathBuf;

use crate::app::office_state_error::OfficeStateError;
use crate::claude::claude_download_error::ClaudeDownloadError;
use crate::database::database_error::DatabaseError;
use crate::multirepo::multirepo_error::MultirepoError;
use crate::settings::settings_error::SettingsError;
use crate::workspace::workspace_error::WorkspaceError;

/// Why the office refuses to start, each said in one line to the person who started it.
#[derive(Debug, thiserror::Error)]
pub enum LaunchError {
    #[error(transparent)]
    Workspace(#[from] WorkspaceError),
    #[error(transparent)]
    Repositories(Box<MultirepoError>),
    #[error(transparent)]
    Settings(#[from] SettingsError),
    #[error(transparent)]
    Database(#[from] DatabaseError),
    #[error(transparent)]
    OfficeState(#[from] OfficeStateError),
    #[error(
        "the office isn't set up in {} yet: nobody could sign in to it. Run `agent-office setup` there first.",
        .0.display()
    )]
    SetupUnfinished(PathBuf),
    #[error("the office can't listen on {address}: {source}")]
    Listen { address: String, source: std::io::Error },
    #[error("the office can't find this machine's addresses in the local network: {0}")]
    Network(std::io::Error),
    #[error("the office can't make requests to GitHub: {0}")]
    GithubClient(reqwest::Error),
    #[error("the office can't run its agents: {0}")]
    Claude(#[from] ClaudeDownloadError),
    #[error(
        "an office is already running in {}. Stop it with `agent-office stop` there first.",
        .0.display()
    )]
    AlreadyRunning(PathBuf),
    #[error("the office can't use its run folder or `~/.agent-office`: {0}")]
    RunDirectory(std::io::Error),
    #[error("the office can't find your home folder")]
    NoHome,
    #[error("couldn't run the office in the background: {0}")]
    Background(std::io::Error),
    #[error("the office didn't open:\n{printed}")]
    NeverOpened { printed: String },
    #[error("the office is still starting. Try again in a moment.")]
    StillStarting,
    #[error("the office didn't stop. Its process is {process_id}.")]
    NeverStopped { process_id: u32 },
    #[error("couldn't find the folder the office was started in: {0}")]
    CurrentDirectory(std::io::Error),
}
