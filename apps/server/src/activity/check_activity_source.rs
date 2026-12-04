use super::activity_source::ActivitySource;
use crate::validation::require_filled::require_filled;

/// Refuses an empty session id, or an agent id that is there but empty.
pub fn check_activity_source(source: &ActivitySource) -> Result<(), String> {
    require_filled("session_id", &source.session_id)?;

    source
        .agent_id
        .as_deref()
        .map_or(Ok(()), |agent_id| require_filled("agent_id", agent_id))
}
