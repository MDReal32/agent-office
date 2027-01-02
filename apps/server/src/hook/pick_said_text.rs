use std::path::Path;

use serde_json::{Map, Value};

use super::constants::{TOOL_EVENT, TRANSCRIPT_TAIL_BYTES};
use super::cut_text::cut_text;
use super::find_said_text::find_said_text;
use super::read_file_tail::read_file_tail;
use super::transcript_entries::transcript_entries;

/// Before a session's own tool call, what it last said, so the office can show it as the session works
/// instead of only when the turn ends. Nothing for a subagent's call or another hook event.
pub fn pick_said_text(hook_input: &Map<String, Value>) -> std::io::Result<Map<String, Value>> {
    let text_of = |field: &str| hook_input.get(field).and_then(Value::as_str);
    let is_own_call = text_of("hook_event_name") == Some(TOOL_EVENT) && text_of("agent_id").is_none();
    let Some(transcript) = text_of("transcript_path").filter(|_| is_own_call) else {
        return Ok(Map::new());
    };
    let tail = read_file_tail(Path::new(transcript), TRANSCRIPT_TAIL_BYTES)?;
    let Some(said) = find_said_text(transcript_entries(&tail)) else {
        return Ok(Map::new());
    };

    Ok(Map::from_iter([
        ("assistant_message_id".to_owned(), Value::from(said.message_id)),
        ("assistant_text".to_owned(), Value::from(cut_text(&said.text))),
    ]))
}
