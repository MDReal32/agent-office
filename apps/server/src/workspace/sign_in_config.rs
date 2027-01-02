use serde::Deserialize;

/// Who may enter the office: the members of this GitHub organization.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignInConfig {
    #[serde(rename = "github-org")]
    pub github_org: Option<String>,
}
