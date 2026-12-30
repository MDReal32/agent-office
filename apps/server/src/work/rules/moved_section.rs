use serde::{Deserialize, Serialize};

/// A section of `CLAUDE.md` that becomes a rules file of its own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedSection {
    /// The line it begins with, such as `## Database`.
    pub heading: String,
    pub file: String,
    /// The files it is about, none when it holds for every task.
    pub paths: Vec<String>,
}
