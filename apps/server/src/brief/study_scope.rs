use serde::Deserialize;

/// Which repositories to study at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StudyScope {
    All,
    /// Those without a brief.
    Missing,
}
