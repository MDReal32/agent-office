use super::activity_context::ActivityContext;
use super::end_session_work::end_session_work;
use super::session_desk_id::session_desk_id;
use crate::events::office_event::OfficeEvent;

/// A session that ended leaves its desk, so an office open for weeks doesn't fill up with sessions long
/// gone. What was said in it stays in the chat, and it is seated again when someone resumes it.
pub fn map_session_ended(session_id: &str, context: &mut ActivityContext) -> Vec<OfficeEvent> {
    let mut events = end_session_work(session_id, context.memory);
    let desk_id = session_desk_id(session_id);
    if (context.clear_session)(&desk_id) {
        events.push(OfficeEvent::OccupantLeft { actor_id: desk_id });
    }

    events
}
