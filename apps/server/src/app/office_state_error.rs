use crate::database::database_error::DatabaseError;
use crate::floor_plan::floor_plan_error::FloorPlanError;

/// Why the office can't build what its routes share.
#[derive(Debug, thiserror::Error)]
pub enum OfficeStateError {
    #[error(transparent)]
    FloorPlan(#[from] FloorPlanError),
    #[error(transparent)]
    Database(#[from] DatabaseError),
}

impl From<rusqlite::Error> for OfficeStateError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Database(DatabaseError::from(error))
    }
}
