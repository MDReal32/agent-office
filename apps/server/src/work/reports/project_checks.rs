use serde::Deserialize;

/// Whether the project's own checks ran in a review. It is a choice and no text, since an agent writes
/// "nothing was blocked" where a reason is asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProjectChecks {
    Ran,
    /// The project has none.
    None,
    Blocked,
}
