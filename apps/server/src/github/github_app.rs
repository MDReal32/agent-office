use super::entrance::Entrance;

/// The GitHub App people sign in with, and who of them may enter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GithubApp {
    pub entrance: Entrance,
    pub client_id: String,
    pub client_secret: String,
    pub redirect_uri: String,
}
