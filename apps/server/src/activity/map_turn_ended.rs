use super::activity_context::ActivityContext;
use super::activity_source::ActivitySource;
use super::seat_actor::seat_actor;
use crate::events::chat_message_event::ChatMessageEvent;
use crate::events::office_event::OfficeEvent;
use crate::events::with_arrival::with_arrival;
use crate::events::work_finished_status::WorkFinishedStatus;

/// A session's turn ends at its own desk, with its closing text as the report and as its reply in the
/// session's conversation, unless it already said that text between its tool calls. A subagent's turn
/// is no reply to the founder, so it only ends its work. `reply` is None when the turn failed because
/// the API stopped it.
pub fn map_turn_ended(source: &ActivitySource, reply: Option<&str>, context: &mut ActivityContext) -> Vec<OfficeEvent> {
    let seating = seat_actor(source, context);
    let desk_id = seating.occupant.id.clone();
    let is_session = source.agent_id.is_none();
    let already_said = is_session && context.memory.said.get(&desk_id).map(|said| said.text.as_str()) == reply;
    if is_session {
        context.memory.said.remove(&desk_id);
    }
    let mut events = Vec::new();
    if let Some(reply) = reply.filter(|reply| is_session && !reply.trim().is_empty() && !already_said) {
        events.push(OfficeEvent::ChatMessage(ChatMessageEvent {
            actor_id: desk_id.clone(),
            text: reply.to_owned(),
            conversation_id: Some(desk_id.clone()),
            image_ids: None,
        }));
    }
    events.push(OfficeEvent::WorkFinished {
        actor_id: desk_id,
        task_id: source.session_id.clone(),
        status: if reply.is_some() {
            WorkFinishedStatus::Completed
        } else {
            WorkFinishedStatus::Failed
        },
        summary: reply.unwrap_or_default().to_owned(),
        usage: None,
        session_id: Some(source.session_id.clone()),
    });

    with_arrival(seating, events)
}
