use super::entrance::Entrance;

/// The GitHub App people sign in with, and who of them may enter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GithubApp {
    pub entrance: Entrance,
    pub client_id: String,
    pub client_secret: String,
    /// Where GitHub sends people back to who don't say which address they opened the office at.
    pub redirect_uri: String,
}
