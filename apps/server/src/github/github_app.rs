/// The GitHub App people sign in with, and the organization whose members may enter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GithubApp {
    pub github_org: String,
    pub client_id: String,
    pub client_secret: String,
    pub redirect_uri: String,
}
