use super::map_content_block::map_content_block;
use super::mapping_context::MappingContext;
use crate::claude::messages::assistant_message::AssistantMessage;
use crate::events::office_event::OfficeEvent;

/// A message with no parent tool call is the session lead's own; any other belongs to the agent
/// whose Agent tool call it names.
pub fn map_assistant_message(message: &AssistantMessage, context: &MappingContext) -> Vec<OfficeEvent> {
    let (actor_id, lead) = match &message.parent_tool_use_id {
        None => (context.lead.actor_id.clone(), Some(context.lead)),
        Some(tool_use_id) => match context.tasks.occupant_of_tool_use(tool_use_id) {
            Some(actor_id) => (actor_id, None),
            None => return Vec::new(),
        },
    };

    message
        .message
        .content
        .iter()
        .flat_map(|block| map_content_block(block, &actor_id, lead))
        .collect()
}
