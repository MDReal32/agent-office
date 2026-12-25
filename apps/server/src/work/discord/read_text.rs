use serde_json::Value;

use super::send_error::SendError;

/// A text Discord's answer must have.
pub fn read_text(answer: &Value, name: &str) -> Result<String, SendError> {
    answer[name]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| SendError::Unreachable(format!("Discord's answer has no {name}")))
}
