use serde_json::Value;

/// A transcript's line as an entry of the conversation itself, or `None` for a subagent's entry and for
/// a line that isn't JSON, such as the last one while Claude Code is still writing it.
pub fn conversation_entry(line: &str) -> Option<Value> {
    serde_json::from_str::<Value>(line)
        .ok()
        .filter(|entry| entry["isSidechain"] != true)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::conversation_entry;

    #[test]
    fn leaves_out_a_subagents_entry_and_a_line_cut_short() {
        let line = r#"{"type":"user","message":{"content":"Go."}}"#;

        assert_eq!(
            conversation_entry(line),
            Some(json!({ "type": "user", "message": { "content": "Go." } }))
        );
        assert_eq!(conversation_entry(r#"{"type":"user","isSidechain":true}"#), None);
        assert_eq!(conversation_entry(r#"{"type":"user","mess"#), None);
    }
}
