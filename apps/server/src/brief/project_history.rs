/// What git and GitHub tell of the project, each None when it can't be read, as in a workspace that
/// isn't on GitHub.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProjectHistory {
    pub repository: Option<String>,
    pub commits: Option<String>,
    pub issues: Option<String>,
}
