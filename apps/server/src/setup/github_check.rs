/// Whether GitHub knows a GitHub App's client ID and secret.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GithubCheck {
    Accepted,
    Refused,
}
