use super::activity_context::ActivityContext;
use super::said_text::SaidText;
use super::tool_used::ToolUsed;
use crate::events::chat_message_event::ChatMessageEvent;
use crate::events::office_event::OfficeEvent;

/// What a session says to the founder between its tool calls, put in its conversation as it works
/// instead of only its closing text when the turn ends. Each message is said once, however many tool
/// calls follow it, and a text the session already said is not said again under another message id,
/// as when the office restarted and read it back from the chat history.
pub fn map_said_text(tool: &ToolUsed, desk_id: &str, context: &mut ActivityContext) -> Vec<OfficeEvent> {
    let (None, Some(message_id), Some(text)) =
        (&tool.source.agent_id, &tool.assistant_message_id, &tool.assistant_text)
    else {
        return Vec::new();
    };
    if text.trim().is_empty() {
        return Vec::new();
    }
    let said_before = context
        .memory
        .said
        .get(desk_id)
        .is_some_and(|last| last.message_id.as_ref() == Some(message_id) || &last.text == text);
    if said_before {
        return Vec::new();
    }
    context.memory.said.insert(
        desk_id.to_owned(),
        SaidText {
            message_id: Some(message_id.clone()),
            text: text.clone(),
        },
    );

    vec![OfficeEvent::ChatMessage(ChatMessageEvent {
        actor_id: desk_id.to_owned(),
        text: text.clone(),
        conversation_id: Some(desk_id.to_owned()),
        image_ids: None,
    })]
}
