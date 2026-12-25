use serde_json::json;

use super::constants::{AGENT_INSTRUCTIONS, CALLED_ROLE_SPAWN_DEPTH, MAX_SUBAGENT_SPAWN_DEPTH_VARIABLE};
use super::session_role::SessionRole;
use super::writers::build_writer_instructions::build_writer_instructions;
use crate::workspace::writer_config::WriterConfig;

/// An agent a founder writes to directly runs as its session's main thread, kept from starting agents
/// that start others. A writer is told what it may change.
pub fn build_agent_role(agent_id: &str, writer: Option<&WriterConfig>) -> SessionRole {
    SessionRole {
        agent: Some(agent_id.to_owned()),
        model: None,
        backup_model: None,
        effort: None,
        instructions: writer.map_or_else(|| AGENT_INSTRUCTIONS.to_owned(), build_writer_instructions),
        settings: Some(json!({ "env": { MAX_SUBAGENT_SPAWN_DEPTH_VARIABLE: CALLED_ROLE_SPAWN_DEPTH } })),
    }
}
