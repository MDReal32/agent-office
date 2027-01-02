use super::activity_source::ActivitySource;
use super::check_activity_name::check_activity_name;
use super::check_agent_type::check_agent_type;

/// Refuses a session or agent id that can't be one, or a subagent no agent can be. An agent type that
/// is there but empty names no subagent.
pub fn check_activity_source(source: &ActivitySource) -> Result<(), String> {
    check_activity_name("session_id", &source.session_id)?;
    if let Some(agent_id) = &source.agent_id {
        check_activity_name("agent_id", agent_id)?;
    }

    match source.agent_type.as_deref() {
        None | Some("") => Ok(()),
        Some(agent_type) => check_agent_type("agent_type", agent_type),
    }
}
