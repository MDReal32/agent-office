use serde_json::Value;

/// The text a transcript's entry holds: its content when that is a string, otherwise its text blocks
/// joined.
pub fn text_blocks_of_entry(entry: &Value) -> String {
    let content = &entry["message"]["content"];
    if let Some(text) = content.as_str() {
        return text.to_owned();
    }
    let blocks: Vec<&str> = content
        .as_array()
        .into_iter()
        .flatten()
        .filter(|block| block["type"] == "text")
        .filter_map(|block| block["text"].as_str())
        .filter(|text| !text.trim().is_empty())
        .collect();

    blocks.join("\n\n")
}
