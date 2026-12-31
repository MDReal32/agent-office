use serde::{Deserialize, Serialize};

use super::constants::{PREPARATION_TRIES, PREPARATION_VERSION};

/// How far a project is prepared.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectPreparation {
    /// The preparation it had last, 0 when it had none.
    pub version: u32,
    pub tries: u32,
    pub retry_at: i64,
    /// What was done, or why the last try failed.
    pub note: String,
}

impl ProjectPreparation {
    pub fn is_done(&self) -> bool {
        self.version >= PREPARATION_VERSION
    }

    pub fn has_failed(&self) -> bool {
        !self.is_done() && self.tries >= PREPARATION_TRIES
    }

    pub fn is_open(&self) -> bool {
        !self.is_done() && !self.has_failed()
    }
}
