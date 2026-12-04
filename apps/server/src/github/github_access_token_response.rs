use serde::Deserialize;

/// GitHub answers a code it refuses with `200 OK` and an `error` field, not with an error status.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum GithubAccessTokenResponse {
    Granted { access_token: String },
    Refused { error: String },
}
