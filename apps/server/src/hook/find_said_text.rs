use serde_json::Value;

use super::is_person_prompt::is_person_prompt;
use super::said_in_transcript::SaidInTranscript;
use super::text_blocks_of_entry::text_blocks_of_entry;

/// What the session last said in its current turn, from its entries, the latest first: the text of its
/// latest message that has any, or None when it has said nothing since the person's prompt. Claude Code
/// writes a message in several entries, one after another.
pub fn find_said_text(entries: impl Iterator<Item = Value>) -> Option<SaidInTranscript> {
    let mut message_id: Option<String> = None;
    let mut texts = Vec::new();
    for entry in entries {
        let is_assistant = entry["type"] == "assistant";
        if let Some(said_id) = &message_id {
            if !is_assistant || entry["message"]["id"] != said_id.as_str() {
                break;
            }
        } else if is_person_prompt(&entry) {
            return None;
        }
        let text = if is_assistant {
            text_blocks_of_entry(&entry)
        } else {
            String::new()
        };
        if text.is_empty() {
            continue;
        }
        let Some(id) = entry["message"]["id"].as_str() else {
            continue;
        };
        message_id = Some(id.to_owned());
        texts.push(text);
    }
    texts.reverse();

    message_id.map(|message_id| SaidInTranscript {
        message_id,
        text: texts.join("\n\n"),
    })
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::find_said_text;
    use crate::hook::said_in_transcript::SaidInTranscript;
    use crate::hook::transcript_entries::transcript_entries;

    fn prompt(text: &str) -> Value {
        json!({ "type": "user", "message": { "role": "user", "content": text } })
    }

    fn said(id: &str, block: Value) -> Value {
        json!({ "type": "assistant", "message": { "id": id, "content": [block] } })
    }

    fn text(text: &str) -> Value {
        json!({ "type": "text", "text": text })
    }

    fn tool_use() -> Value {
        json!({ "type": "tool_use", "name": "Read" })
    }

    fn tool_result() -> Value {
        json!({ "type": "user", "message": { "content": [{ "type": "tool_result", "content": "ok" }] } })
    }

    fn find(entries: &[Value]) -> Option<SaidInTranscript> {
        let lines: Vec<String> = entries.iter().map(Value::to_string).collect();

        find_said_text(transcript_entries(&format!("{}\n{{\"type\":\"assi", lines.join("\n"))))
    }

    #[test]
    fn finds_what_the_session_last_said_in_this_turn_past_its_tool_calls() {
        let mut subagent = said("msg_4", text("A subagent's note"));
        subagent["isSidechain"] = json!(true);

        let found = find(&[
            prompt("Fix the labels"),
            said("msg_1", text("Looking at the labels.")),
            said("msg_1", tool_use()),
            tool_result(),
            said("msg_2", json!({ "type": "thinking", "thinking": "..." })),
            said("msg_2", text("Found it.")),
            said("msg_2", text("Fixing now.")),
            said("msg_2", tool_use()),
            tool_result(),
            said("msg_3", tool_use()),
            subagent,
        ]);

        assert_eq!(
            found,
            Some(SaidInTranscript {
                message_id: "msg_2".to_owned(),
                text: "Found it.\n\nFixing now.".to_owned()
            })
        );
    }

    #[test]
    fn finds_nothing_said_since_the_person_prompt() {
        let found = find(&[
            said("msg_1", text("Last turn's reply")),
            prompt("Next task"),
            said("msg_2", tool_use()),
        ]);

        assert_eq!(found, None);
        assert_eq!(find(&[]), None);
    }
}
