use serde::{Deserialize, Serialize};

/// Something found on the web, and the page that says it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResearchFinding {
    pub topic: String,
    pub finding: String,
    pub source: String,
}
