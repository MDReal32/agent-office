use std::path::PathBuf;

/// The workspace setup runs in. A new one has no `office.yml` yet: setup writes it once every question
/// is answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocatedWorkspace {
    pub root: PathBuf,
    pub is_new: bool,
    pub github_org: Option<String>,
}
