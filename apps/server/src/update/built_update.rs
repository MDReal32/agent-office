use std::path::PathBuf;

/// A newer version of the office, ready to take its place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltUpdate {
    pub commit: String,
    pub executable: PathBuf,
    /// The titles of the features it brings.
    pub features: Vec<String>,
}
