use serde::{Deserialize, Serialize};

/// A rules file that loads with every request, and the files it is about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScopedRule {
    pub file: String,
    pub paths: Vec<String>,
}
