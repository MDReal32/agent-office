/// A started sign-in waiting for GitHub to send the browser back.
#[derive(Debug, Clone)]
pub struct PendingGithubSignIn {
    pub code_verifier: String,
    pub expires_at: i64,
}
