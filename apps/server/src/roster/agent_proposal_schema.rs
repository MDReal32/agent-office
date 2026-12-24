use serde_json::{Value, json};

use super::constants::{AGENT_DRAFT_MESSAGE_MAX_LENGTH, ROSTER_ID_PATTERN};
use super::roster_agent_schema::roster_agent_schema;

/// The JSON Schema of an `AgentProposalInput`, the input of the office's `propose_agent` tool.
pub fn agent_proposal_schema() -> Value {
    let nullable_id = json!({
        "anyOf": [{ "type": "string", "pattern": ROSTER_ID_PATTERN }, { "type": "null" }]
    });

    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["roomId", "changing", "note", "agent"],
        "properties": {
            "roomId": nullable_id,
            "changing": nullable_id,
            "note": { "type": "string", "maxLength": AGENT_DRAFT_MESSAGE_MAX_LENGTH },
            "agent": roster_agent_schema(),
        },
    })
}
