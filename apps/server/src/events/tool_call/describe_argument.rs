use serde_json::Value;

use super::constants::ARGUMENT_LENGTH;
use super::hide_in_code::hide_in_code;
use crate::work::text::shorten::shorten;

/// An argument's value on one line, None when it says nothing, such as an option that is off.
pub fn describe_argument(value: &Value) -> Option<String> {
    let text = match value {
        Value::Null | Value::Bool(false) => return None,
        Value::String(text) => text.clone(),
        other => other.to_string(),
    };

    (!text.trim().is_empty()).then(|| shorten(&hide_in_code(&text), ARGUMENT_LENGTH))
}
