/// What git and GitHub tell of a repository, each None when it can't be read, as in a workspace that
/// isn't on GitHub.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProjectHistory {
    /// The repository's folder, as seen from the workspace, and empty when it is the workspace.
    pub folder: String,
    pub repository: Option<String>,
    pub commits: Option<String>,
    pub issues: Option<String>,
}
