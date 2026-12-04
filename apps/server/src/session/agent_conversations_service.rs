use std::sync::Arc;

use super::agent_conversation_registry::AgentConversationRegistry;
use super::founder_message::FounderMessage;
use super::publish_founder_message::publish_founder_message;
use super::run_agent_conversation::run_agent_conversation;
use super::session_tools::SessionTools;
use crate::claude::user_message::user_message;
use crate::events::office_event::OfficeEvent;
use crate::exceptions::http_exception::HttpException;
use crate::messages::message_image::MessageImage;

// TODO: let a `writers` agent change what its entry allows and queue its requests, as the Nest server's writer queues did.
/// Runs the agents a founder writes to directly, each in a Claude Code session of its own with the
/// agent as its main thread, started on its first message and kept for the next, so the agent keeps
/// its conversation. The session's id is saved, so a restart resumes it.
#[derive(Debug)]
pub struct AgentConversationsService {
    tools: SessionTools,
    conversations: Arc<AgentConversationRegistry>,
}

impl AgentConversationsService {
    pub fn new(tools: SessionTools) -> Self {
        Self {
            tools,
            conversations: Arc::default(),
        }
    }

    pub fn send(
        &self,
        agent_id: &str,
        founder_desk_id: &str,
        text: &str,
        images: &[MessageImage],
    ) -> Result<(), HttpException> {
        publish_founder_message(
            &self.tools.events,
            &self.tools.images,
            &FounderMessage {
                founder_desk_id: founder_desk_id.to_owned(),
                text: text.to_owned(),
                images: images.to_vec(),
                conversation_id: Some(agent_id.to_owned()),
            },
        )?;
        self.tools.events.publish(OfficeEvent::WorkStarted {
            actor_id: agent_id.to_owned(),
            task_id: uuid::Uuid::new_v4().to_string(),
            assignment: text.to_owned(),
        });
        self.conversations
            .send_or_start(agent_id, user_message(text, images), |prompts, conversation| {
                tokio::spawn(run_agent_conversation(
                    self.tools.clone(),
                    agent_id.to_owned(),
                    prompts,
                    self.conversations.clone(),
                    conversation,
                ));
            });

        Ok(())
    }
}
