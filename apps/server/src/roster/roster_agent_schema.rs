use serde_json::{Value, json};

use super::constants::{HEX_COLOR_PATTERN, ROSTER_ID_PATTERN};

/// The JSON Schema of a `RosterAgent`, for an agent's tool input and Claude's answers.
pub fn roster_agent_schema() -> Value {
    let color = json!({ "type": "string", "pattern": HEX_COLOR_PATTERN });
    let look = json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["skin", "hair", "hairColor", "top", "bottom", "glasses", "beard"],
        "properties": {
            "skin": color,
            "hair": { "type": "string", "enum": ["bald", "bun", "curly", "long", "ponytail", "short"] },
            "hairColor": color,
            "top": color,
            "bottom": color,
            "glasses": { "type": "boolean" },
            "beard": { "type": "boolean" },
        },
    });
    let person = json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["name", "gender", "look"],
        "properties": {
            "name": { "type": "string", "minLength": 1 },
            "gender": { "type": "string", "enum": ["female", "male"] },
            "look": look,
        },
    });

    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["id", "description", "department", "model", "backupModel", "effort", "tools", "person", "instructions"],
        "properties": {
            "id": { "type": "string", "pattern": ROSTER_ID_PATTERN },
            "description": { "type": "string", "minLength": 1 },
            "department": nullable(json!({ "type": "string", "pattern": ROSTER_ID_PATTERN })),
            "model": nullable(json!({ "type": "string", "minLength": 1 })),
            "backupModel": nullable(json!({ "type": "string", "minLength": 1 })),
            "effort": nullable(json!({ "type": "string", "enum": ["low", "medium", "high", "xhigh", "max"] })),
            "tools": { "type": "array", "items": { "type": "string", "minLength": 1 } },
            "person": nullable(person),
            "instructions": { "type": "string" },
        },
    })
}

fn nullable(schema: Value) -> Value {
    json!({ "anyOf": [schema, { "type": "null" }] })
}
