use crate::claude::messages::content_block::ContentBlock;
use crate::events::chat_message_event::ChatMessageEvent;
use crate::events::office_event::OfficeEvent;
use crate::events::tool_call::describe_tool_call::describe_tool_call;
use crate::session::session_lead::SessionLead;

/// Only the session lead's text is chat, said in the lead's conversation. A subagent's text is its
/// working notes, so it has no lead here; what it hands back arrives in its task notification instead.
pub fn map_content_block(block: &ContentBlock, actor_id: &str, lead: Option<&SessionLead>) -> Option<OfficeEvent> {
    match (block, lead) {
        (ContentBlock::ToolUse { name, input }, _) => Some(OfficeEvent::WorkTool {
            actor_id: actor_id.to_owned(),
            tool: name.clone(),
            detail: describe_tool_call(input, None),
        }),
        (ContentBlock::Text { text }, Some(lead)) => Some(OfficeEvent::ChatMessage(ChatMessageEvent {
            actor_id: actor_id.to_owned(),
            text: text.clone(),
            conversation_id: lead.conversation_id.clone(),
            image_ids: None,
        })),
        _ => None,
    }
}
