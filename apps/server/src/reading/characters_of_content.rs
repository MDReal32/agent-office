use serde_json::Value;

/// How many characters of text a message or a tool's result holds: all of it when it is a string, else
/// its text blocks. An image counts for nothing.
pub fn characters_of_content(content: &Value) -> usize {
    if let Some(text) = content.as_str() {
        return text.chars().count();
    }

    content
        .as_array()
        .into_iter()
        .flatten()
        .filter(|block| block["type"] == "text")
        .filter_map(|block| block["text"].as_str())
        .map(|text| text.chars().count())
        .sum()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::characters_of_content;

    #[test]
    fn counts_characters_of_a_string_and_of_text_blocks_but_not_of_an_image() {
        assert_eq!(characters_of_content(&json!("héllo")), 5);
        assert_eq!(
            characters_of_content(&json!([
                { "type": "text", "text": "one" },
                { "type": "image", "source": { "data": "aGVsbG8=" } },
                { "type": "text", "text": "two" }
            ])),
            6
        );
        assert_eq!(characters_of_content(&json!(null)), 0);
    }
}
