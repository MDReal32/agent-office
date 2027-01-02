use serde_json::{Map, Value};

use super::constants::POST_TIMEOUT;
use super::hook_error::HookError;
use crate::constants::OFFICE_API_V1;

/// Sends an activity to the office. One that closed or hangs is no failure: the hook reports to
/// whatever office is open, and the session goes on without it.
pub async fn post_activity(office_url: &str, hook_key: &str, activity: &Map<String, Value>) -> Result<(), HookError> {
    let client = reqwest::Client::builder().no_proxy().timeout(POST_TIMEOUT).build()?;
    let sent = client
        .post(format!("{office_url}{OFFICE_API_V1}/activity"))
        .bearer_auth(hook_key)
        .json(activity)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status);

    match sent {
        Err(error) if !error.is_connect() && !error.is_timeout() => Err(HookError::Office(error)),
        _ => Ok(()),
    }
}
