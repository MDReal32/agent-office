use super::turn_end::TurnEnd;
use crate::claude::messages::result_message::ResultMessage;

/// How a turn ended, by the message Claude Code ends it with.
pub fn describe_turn_end(result: &ResultMessage) -> TurnEnd {
    let text = result.result.clone().unwrap_or_default();
    if !result.is_error {
        return Ok(text);
    }

    Err(if text.trim().is_empty() {
        result.subtype.clone()
    } else {
        text
    })
}
