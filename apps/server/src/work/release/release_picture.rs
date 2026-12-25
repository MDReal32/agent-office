use std::path::PathBuf;

use crate::work::tasks::task_phase::TaskPhase;

/// A screenshot the release shows, and where it goes on the evidence branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleasePicture {
    pub feature_id: i64,
    pub phase: TaskPhase,
    pub file: PathBuf,
    pub path: String,
}
