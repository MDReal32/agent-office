/// A started sign-in waiting for GitHub to send the browser back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingGithubSignIn {
    pub code_verifier: String,
    /// Where GitHub sends the browser back to, which it wants to hear again for the code.
    pub callback_url: String,
    pub expires_at: i64,
}
