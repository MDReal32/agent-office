use std::path::PathBuf;

use crate::workspace::workspace_error::WorkspaceError;

/// Why the office can't read the workspace's rooms and agents.
#[derive(Debug, thiserror::Error)]
pub enum FloorPlanError {
    #[error(transparent)]
    Workspace(#[from] WorkspaceError),
    #[error("the agent file {} is not valid: {reason}", .path.display())]
    AgentFileInvalid { path: PathBuf, reason: String },
    #[error("the person in {} is not valid: {reason}", .path.display())]
    PersonFileInvalid { path: PathBuf, reason: String },
    #[error("couldn't read {}: {source}", .path.display())]
    Read { path: PathBuf, source: std::io::Error },
}
