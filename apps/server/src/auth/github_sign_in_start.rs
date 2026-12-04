use serde::Serialize;

/// GitHub's sign-in page to send the browser to, and the state the page checks GitHub sends back.
#[derive(Debug, Clone, Serialize)]
pub struct GithubSignInStart {
    pub url: String,
    pub state: String,
}
