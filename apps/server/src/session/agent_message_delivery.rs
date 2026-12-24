use std::sync::Arc;

use super::agent_conversation_registry::AgentConversationRegistry;
use super::agent_message::AgentMessage;
use super::run_agent_conversation::run_agent_conversation;
use super::session_tools::SessionTools;
use crate::claude::user_message::user_message;
use crate::events::office_event::OfficeEvent;

/// Hands an agent a message in its open conversation, or opens the conversation with it, and draws the
/// agent at work from then on.
#[derive(Debug, Clone)]
pub struct AgentMessageDelivery {
    pub tools: SessionTools,
    pub conversations: Arc<AgentConversationRegistry>,
}

impl AgentMessageDelivery {
    pub fn deliver(&self, agent_id: &str, message: &AgentMessage) {
        self.tools.events.publish(OfficeEvent::WorkStarted {
            actor_id: agent_id.to_owned(),
            task_id: uuid::Uuid::new_v4().to_string(),
            assignment: message.text.clone(),
        });
        let prompt = user_message(&message.text, &message.images);
        self.conversations
            .send_or_start(agent_id, prompt, |prompts, conversation| {
                tokio::spawn(run_agent_conversation(
                    self.tools.clone(),
                    agent_id.to_owned(),
                    prompts,
                    self.conversations.clone(),
                    conversation,
                ));
            });
    }
}
