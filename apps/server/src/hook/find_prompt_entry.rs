use serde_json::{Map, Value};

use super::is_person_prompt::is_person_prompt;
use super::text_blocks_of_entry::text_blocks_of_entry;

/// The entry of the person's latest prompt, when it is the prompt the hook was given: the same prompt
/// id, or the same text when Claude Code gave no id. None when it isn't written yet.
pub fn find_prompt_entry(mut entries: impl Iterator<Item = Value>, hook_input: &Map<String, Value>) -> Option<Value> {
    let latest = entries.find(is_person_prompt)?;
    let is_same = match hook_input.get("prompt_id").and_then(Value::as_str) {
        Some(id) => latest["promptId"] == id,
        None => {
            let prompt = hook_input.get("prompt").and_then(Value::as_str).unwrap_or_default();
            text_blocks_of_entry(&latest).trim() == prompt.trim()
        }
    };

    is_same.then_some(latest)
}
