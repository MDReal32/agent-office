use serde_json::{Value, json};

use super::constants::{BRIEF_MAX_LENGTH, BRIEF_MAX_QUESTIONS};

/// The JSON Schema of a `BriefDraft`.
pub fn brief_draft_schema() -> Value {
    let text = json!({ "type": "string", "minLength": 1 });

    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["text", "questions", "changes"],
        "properties": {
            "text": { "type": "string", "minLength": 1, "maxLength": BRIEF_MAX_LENGTH },
            "questions": {
                "type": "array",
                "maxItems": BRIEF_MAX_QUESTIONS,
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["question", "why", "guess"],
                    "properties": { "question": text, "why": text, "guess": text },
                },
            },
            "changes": { "type": "string" },
        },
    })
}
