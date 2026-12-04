use std::sync::Arc;

use super::find_addressee::find_addressee;
use super::send_message::SendMessage;
use super::send_message_response::SendMessageResponse;
use crate::exceptions::http_exception::HttpException;
use crate::floor_plan::floor_plan_service::FloorPlanService;
use crate::session::agent_conversations_service::AgentConversationsService;
use crate::session::mentionable_agent_ids::mentionable_agent_ids;
use crate::session::office_session_service::OfficeSessionService;

/// Hands each founder's message to the one it is for: PM, or a department agent directly, in the
/// agent's own conversation.
#[derive(Debug)]
pub struct ChatService {
    pub floor_plan: Arc<FloorPlanService>,
    pub pm: Arc<OfficeSessionService>,
    pub agents: Arc<AgentConversationsService>,
}

impl ChatService {
    pub fn send(&self, founder_desk_id: &str, message: &SendMessage) -> Result<SendMessageResponse, HttpException> {
        let text = message.trimmed_text();
        let agent_ids = mentionable_agent_ids(&self.floor_plan.current());
        let agent_id = find_addressee(message.conversation_id.as_deref(), text, &agent_ids)?;
        match &agent_id {
            None => self.pm.send(founder_desk_id, text, &message.images)?,
            Some(agent_id) => self.agents.send(agent_id, founder_desk_id, text, &message.images)?,
        }

        Ok(SendMessageResponse {
            conversation_id: agent_id,
        })
    }
}
