use std::process::ExitStatus;

#[derive(Debug, thiserror::Error)]
pub enum ClaudeError {
    #[error("Claude Code could not be started: {0}")]
    Spawn(#[source] std::io::Error),
    #[error("Claude Code's output could not be read: {0}")]
    Read(#[source] std::io::Error),
    #[error("Claude Code stopped with {0}")]
    Exited(ExitStatus),
    #[error("Claude Code's session is closed")]
    Closed,
    #[error("Claude Code refused the request: {0}")]
    Refused(String),
    #[error("Claude Code's executable was not found on the PATH")]
    NotFound,
}
