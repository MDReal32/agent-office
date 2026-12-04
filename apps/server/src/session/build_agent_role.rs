use serde_json::json;

use super::constants::{AGENT_INSTRUCTIONS, CALLED_ROLE_SPAWN_DEPTH, MAX_SUBAGENT_SPAWN_DEPTH_VARIABLE};
use super::session_role::SessionRole;

/// An agent a founder writes to directly runs as its session's main thread, kept from starting agents
/// that start others.
pub fn build_agent_role(agent_id: &str) -> SessionRole {
    SessionRole {
        agent: Some(agent_id.to_owned()),
        model: None,
        instructions: AGENT_INSTRUCTIONS.to_owned(),
        settings: Some(json!({ "env": { MAX_SUBAGENT_SPAWN_DEPTH_VARIABLE: CALLED_ROLE_SPAWN_DEPTH } })),
    }
}
