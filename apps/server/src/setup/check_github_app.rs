use reqwest::header::ACCEPT;
use serde::Deserialize;
use serde_json::json;

use super::constants::{GITHUB_ACCEPTED_ERROR, GITHUB_CHECK_CODE, GITHUB_CHECK_TIMEOUT, GITHUB_REFUSED_ERRORS};
use super::github_check::GithubCheck;
use crate::github::constants::GITHUB_USER_AGENT;

#[derive(Deserialize)]
struct CheckResponse {
    error: Option<String>,
}

/// Trades a code GitHub never issued for a token: GitHub refuses a wrong client ID or secret before it
/// looks at the code, so refusing only the code means the pair is right. Nobody has to sign in. Answers
/// the reason when GitHub said neither.
pub async fn check_github_app(
    access_token_url: &str,
    client_id: &str,
    client_secret: &str,
) -> Result<GithubCheck, String> {
    let client = reqwest::Client::builder()
        .timeout(GITHUB_CHECK_TIMEOUT)
        .user_agent(GITHUB_USER_AGENT)
        .build()
        .map_err(|error| error.to_string())?;
    let response = client
        .post(access_token_url)
        .header(ACCEPT, "application/json")
        .json(&json!({ "client_id": client_id, "client_secret": client_secret, "code": GITHUB_CHECK_CODE }))
        .send()
        .await
        .map_err(|error| error.without_url().to_string())?;
    let status = response.status();
    let error = response
        .json::<CheckResponse>()
        .await
        .ok()
        .and_then(|response| response.error);

    match error.as_deref() {
        Some(GITHUB_ACCEPTED_ERROR) => Ok(GithubCheck::Accepted),
        Some(error) if GITHUB_REFUSED_ERRORS.contains(&error) => Ok(GithubCheck::Refused),
        Some(error) => Err(format!("it answered {status}, {error}")),
        None => Err(format!("it answered {status} without saying why")),
    }
}
