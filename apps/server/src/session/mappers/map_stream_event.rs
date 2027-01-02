use crate::claude::messages::content_delta::ContentDelta;
use crate::claude::messages::stream_event::StreamEvent;
use crate::claude::messages::stream_event_message::StreamEventMessage;
use crate::events::office_event::OfficeEvent;
use crate::session::session_lead::SessionLead;

/// The session lead's reply as the API streams it, one piece of text at a time. Thinking, tool input
/// and every subagent's stream stay out of the chat.
pub fn map_stream_event(message: &StreamEventMessage, lead: &SessionLead) -> Vec<OfficeEvent> {
    if message.parent_tool_use_id.is_some() {
        return Vec::new();
    }
    let StreamEvent::ContentBlockDelta {
        delta: ContentDelta::TextDelta { text },
    } = &message.event
    else {
        return Vec::new();
    };

    vec![OfficeEvent::ChatDelta {
        actor_id: lead.actor_id.clone(),
        text: text.clone(),
        conversation_id: lead.conversation_id.clone(),
    }]
}
