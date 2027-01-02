use serde_json::{Value, json};

/// The JSON Schema of `ResearchFindings`.
pub fn research_findings_schema() -> Value {
    let text = json!({ "type": "string", "minLength": 1 });

    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["findings"],
        "properties": {
            "findings": {
                "type": "array",
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["topic", "finding", "source"],
                    "properties": { "topic": text, "finding": text, "source": text },
                },
            },
        },
    })
}
