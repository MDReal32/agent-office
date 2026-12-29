use serde::Deserialize;

/// A repository on GitHub that whoever is signed in on this machine can reach.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct GithubRepository {
    pub full_name: String,
    pub description: Option<String>,
    pub private: bool,
    pub archived: bool,
    pub default_branch: String,
    pub pushed_at: Option<String>,
    pub html_url: String,
    pub can_push: Option<bool>,
}

impl GithubRepository {
    pub fn name(&self) -> &str {
        self.full_name.rsplit('/').next().unwrap_or_default()
    }
}
