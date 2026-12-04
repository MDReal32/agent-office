use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct GithubOrgMembership {
    pub state: String,
}
