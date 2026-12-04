use super::activity_context::ActivityContext;
use super::activity_source::ActivitySource;
use super::session_desk_id::session_desk_id;
use crate::floor_plan::seating::Seating;

/// Seats whoever did something: the subagent it happened in, by its type, or else the session at its
/// own desk.
pub fn seat_actor(source: &ActivitySource, context: &ActivityContext) -> Seating {
    match (&source.agent_id, &source.agent_type) {
        (Some(agent_id), Some(agent_type)) if !agent_id.is_empty() && !agent_type.is_empty() => {
            (context.seat_agent)(agent_type)
        }
        _ => (context.seat_session)(&session_desk_id(&source.session_id)),
    }
}
