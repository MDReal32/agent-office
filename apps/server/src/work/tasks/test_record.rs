use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::task_phase::TaskPhase;

/// What one test of a feature did and found, for the release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestRecord {
    pub phase: TaskPhase,
    pub commit: String,
    pub passed: bool,
    pub tried: Vec<String>,
    pub bugs: Vec<String>,
    pub not_verified: Vec<String>,
    pub screenshots: Vec<PathBuf>,
}
