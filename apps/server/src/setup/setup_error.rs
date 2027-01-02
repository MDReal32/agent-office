use std::path::PathBuf;

use crate::database::database_error::DatabaseError;
use crate::programs::program_error::ProgramError;
use crate::settings::settings_error::SettingsError;
use crate::workspace::workspace_error::WorkspaceError;

/// Why setup ended before it was done, each said in one line to the person who ran it.
#[derive(Debug, thiserror::Error)]
pub enum SetupError {
    #[error("Setup stopped. Nothing was saved.")]
    Stopped,
    #[error("Setup asks its questions in a terminal, and this isn't one.")]
    NoTerminal,
    #[error("The terminal can't be used: {0}")]
    Terminal(#[source] std::io::Error),
    #[error("Couldn't check the GitHub App with {host}: {reason}. Nothing was saved.")]
    GithubCheck { host: String, reason: String },
    #[error("Couldn't sign you in with GitHub: {reason}. Nothing was saved.")]
    SignIn { reason: String },
    #[error("Couldn't check the bots with Discord: {reason}. Nothing was saved.")]
    DiscordCheck { reason: String },
    #[error("Installing the office failed: `{command}` ended with {ended}. Run it yourself, then setup again.")]
    Install { command: String, ended: String },
    #[error("Couldn't read {}: {problem}", .file.display())]
    Read { file: PathBuf, problem: String },
    #[error("Couldn't write {}: {problem}", .file.display())]
    Write { file: PathBuf, problem: String },
    #[error("Couldn't prepare the office's starting agents: {0}")]
    StartingAgents(String),
    #[error("Couldn't find the folder setup runs in: {0}")]
    CurrentDirectory(#[source] std::io::Error),
    #[error("Couldn't find the office's own executable: {0}")]
    CurrentExecutable(#[source] std::io::Error),
    #[error(transparent)]
    Program(#[from] ProgramError),
    #[error(transparent)]
    Workspace(#[from] WorkspaceError),
    #[error(transparent)]
    Database(#[from] DatabaseError),
    #[error(transparent)]
    Settings(#[from] SettingsError),
}
