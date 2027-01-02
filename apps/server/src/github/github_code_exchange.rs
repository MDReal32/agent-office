use serde::Serialize;

/// The code GitHub sent the browser back with, exchanged for a user token, with the PKCE verifier its
/// challenge was made from.
#[derive(Debug, Clone, Serialize)]
pub struct GithubCodeExchange<'a> {
    pub client_id: &'a str,
    pub client_secret: &'a str,
    pub code: &'a str,
    pub redirect_uri: &'a str,
    pub code_verifier: &'a str,
}
