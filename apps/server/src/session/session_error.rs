use std::path::PathBuf;

use crate::floor_plan::floor_plan_error::FloorPlanError;
use crate::workspace::workspace_error::WorkspaceError;

#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    #[error(transparent)]
    CoordinatorFile(#[from] FloorPlanError),
    #[error(transparent)]
    RepositoryOffice(#[from] WorkspaceError),
    #[error("the coordinator's instructions could not be read from {path}: {source}")]
    CoordinatorInstructions {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}
