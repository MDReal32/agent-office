use serde_json::{Value, json};

pub fn decisions_schema() -> Value {
    json!({
        "type": "array",
        "description": "Every choice you made that the owner may have made otherwise.",
        "items": {
            "type": "object",
            "additionalProperties": false,
            "required": ["decision", "reason", "rejected"],
            "properties": {
                "decision": { "type": "string" },
                "reason": { "type": "string" },
                "rejected": { "type": "string", "description": "What you decided against, or an empty string." }
            }
        }
    })
}
