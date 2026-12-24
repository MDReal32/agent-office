use serde_json::Value;

/// Whether a transcript's entry is a prompt someone wrote, where the current turn starts, rather than a
/// tool's result or a note Claude Code added to the conversation by itself.
pub fn is_person_prompt(entry: &Value) -> bool {
    if entry["type"] != "user" || entry["isMeta"] == true {
        return false;
    }
    let content = &entry["message"]["content"];

    content.is_string()
        || content
            .as_array()
            .is_some_and(|blocks| blocks.iter().any(|block| block["type"] == "text"))
}
