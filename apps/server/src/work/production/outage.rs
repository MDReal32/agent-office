use serde::{Deserialize, Serialize};

/// A product's trouble that isn't over.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outage {
    pub since: i64,
    pub is_told: bool,
}
