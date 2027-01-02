use serde::Deserialize;

/// What GitHub sends the browser back with: a code, or an error when the person said no.
#[derive(Debug, Deserialize)]
pub struct GithubAnswer {
    pub code: Option<String>,
    pub state: Option<String>,
}
