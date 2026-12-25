use crate::database::database_error::DatabaseError;
use crate::floor_plan::floor_plan_error::FloorPlanError;
use crate::session::session_error::SessionError;

/// Why the office can't build what its routes share.
#[derive(Debug, thiserror::Error)]
pub enum OfficeStateError {
    #[error(transparent)]
    FloorPlan(#[from] FloorPlanError),
    #[error(transparent)]
    Database(#[from] DatabaseError),
    #[error(transparent)]
    Session(#[from] SessionError),
    #[error("couldn't tell where the company works from: {0}")]
    Company(String),
    #[error("the office can't make requests to other services: {0}")]
    HttpClient(reqwest::Error),
    #[error("couldn't draw the hook's key: {0}")]
    HookKey(getrandom::Error),
}

impl From<rusqlite::Error> for OfficeStateError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Database(DatabaseError::from(error))
    }
}
