use crate::workspace::workspace_error::WorkspaceError;

/// Why `agent-office reading` can't count, each said in one sentence.
#[derive(Debug, thiserror::Error)]
pub enum ReadingError {
    #[error(transparent)]
    Workspace(#[from] WorkspaceError),
    #[error("couldn't find the folder this runs in: {0}")]
    CurrentDirectory(std::io::Error),
    #[error("the office can't find your home folder")]
    NoHome,
    #[error(
        "Claude Code's configuration folder isn't there: it is the folder CLAUDE_CONFIG_DIR names, or else .claude in your home folder"
    )]
    NoClaudeConfiguration,
}
