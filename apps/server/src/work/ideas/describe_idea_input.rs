use serde_json::{Value, json};

/// The fields of an idea every agent hands in, for a tool's schema.
pub fn describe_idea_input() -> Value {
    json!({
        "title": {
            "type": "string",
            "description": "What it is, in a few words that no other idea has."
        },
        "text": {
            "type": "string",
            "description": "What people get from it, how it would work, what it costs and what speaks against it. Short and in simple words: the owner decides by this text alone."
        },
        "is_different": {
            "type": "boolean",
            "description": "Set it only after you were told that the idea looks like another one, and it is another one."
        }
    })
}
