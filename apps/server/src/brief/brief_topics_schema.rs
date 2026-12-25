use serde_json::{Value, json};

use super::constants::BRIEF_MAX_TOPICS;

/// The JSON Schema of `BriefTopics`.
pub fn brief_topics_schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["topics"],
        "properties": {
            "topics": {
                "type": "array",
                "minItems": 1,
                "maxItems": BRIEF_MAX_TOPICS,
                "items": { "type": "string", "minLength": 1 },
            },
        },
    })
}
