use serde_json::{Value, json};

use super::constants::ROSTER_ID_PATTERN;
use super::roster_agent_schema::roster_agent_schema;

/// The JSON Schema of an `AgentDraftAnswer`, which Claude answers a draft in.
pub fn agent_draft_answer_schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["reply", "roomId", "agent"],
        "properties": {
            "reply": { "type": "string", "minLength": 1 },
            "roomId": {
                "anyOf": [{ "type": "string", "pattern": ROSTER_ID_PATTERN }, { "type": "null" }]
            },
            "agent": roster_agent_schema(),
        },
    })
}
