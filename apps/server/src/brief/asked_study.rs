use serde::{Deserialize, Serialize};

/// A study somebody asked for that isn't finished, as the office keeps it over a restart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AskedStudy {
    pub repository: String,
    /// One of many waits until the plan's usage lets new work start. One asked for by itself doesn't,
    /// since a person is waiting for it.
    pub waits_for_limit: bool,
}
