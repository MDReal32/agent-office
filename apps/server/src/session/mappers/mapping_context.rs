use crate::claude::messages::assistant_message::AssistantMessage;
use crate::floor_plan::seating::Seating;
use crate::session::session_lead::SessionLead;
use crate::session::task_registry::TaskRegistry;

pub struct MappingContext<'a> {
    pub lead: &'a SessionLead,
    pub tasks: &'a TaskRegistry,
    pub seat_agent: &'a (dyn Fn(&str) -> Seating + Sync),
}

impl MappingContext<'_> {
    /// Who wrote a message: the session's lead when it names no tool call, else the agent whose Agent
    /// tool call it names, None when the office doesn't know that one.
    pub fn author_of(&self, message: &AssistantMessage) -> Option<String> {
        match &message.parent_tool_use_id {
            None => Some(self.lead.actor_id.clone()),
            Some(tool_use_id) => self.tasks.occupant_of_tool_use(tool_use_id),
        }
    }
}
