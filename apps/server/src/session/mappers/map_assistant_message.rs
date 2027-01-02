use super::map_content_block::map_content_block;
use super::mapping_context::MappingContext;
use crate::claude::messages::assistant_message::AssistantMessage;
use crate::events::office_event::OfficeEvent;

/// A message with no parent tool call is the session lead's own; any other belongs to the agent
/// whose Agent tool call it names.
pub fn map_assistant_message(message: &AssistantMessage, context: &MappingContext) -> Vec<OfficeEvent> {
    let Some(actor_id) = context.author_of(message) else {
        return Vec::new();
    };
    let lead = message.parent_tool_use_id.is_none().then_some(context.lead);

    message
        .message
        .content
        .iter()
        .flat_map(|block| map_content_block(block, &actor_id, lead))
        .collect()
}
