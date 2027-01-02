use crate::events::chat_message_event::ChatMessageEvent;
use crate::events::office_event::OfficeEvent;

/// What of an event belongs in the chat's history: a chat message, or an agent's report to PM, which
/// the page shows in PM's chat. Nothing else outlives a restart.
pub fn to_chat_record(event: &OfficeEvent) -> Option<ChatMessageEvent> {
    match event {
        OfficeEvent::ChatMessage(message) => Some(message.clone()),
        OfficeEvent::WorkFinished {
            actor_id,
            summary,
            session_id: None,
            ..
        } if !summary.trim().is_empty() => Some(ChatMessageEvent {
            actor_id: actor_id.clone(),
            text: summary.clone(),
            conversation_id: None,
            image_ids: None,
        }),
        _ => None,
    }
}
