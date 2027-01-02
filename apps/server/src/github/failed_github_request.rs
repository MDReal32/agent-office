use super::exceptions::github_unavailable::github_unavailable;
use crate::exceptions::http_exception::HttpException;

/// Logs a request GitHub never answered, such as one that timed out, and answers 502.
pub fn failed_github_request(what: &str, error: &reqwest::Error) -> HttpException {
    tracing::error!(%error, "GitHub request {what} failed");
    github_unavailable()
}
