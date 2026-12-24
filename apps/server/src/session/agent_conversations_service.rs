use std::sync::Arc;

use super::agent_message::AgentMessage;
use super::agent_message_delivery::AgentMessageDelivery;
use super::founder_message::FounderMessage;
use super::publish_founder_message::publish_founder_message;
use super::session_tools::SessionTools;
use super::writers::writer_queues::WriterQueues;
use crate::exceptions::http_exception::HttpException;
use crate::messages::message_image::MessageImage;
use crate::programs::program_runner::ProgramRunner;

/// Runs the agents a founder writes to directly, each in a Claude Code session of its own with the
/// agent as its main thread, started on its first message and kept for the next, so the agent keeps
/// its conversation. The session's id is saved, so a restart resumes it. A writer's session may change
/// what its `writers` entry allows, and with `clean-checkout` its messages wait in a queue until the
/// office is free.
#[derive(Debug)]
pub struct AgentConversationsService {
    delivery: AgentMessageDelivery,
    queues: WriterQueues,
}

impl AgentConversationsService {
    pub fn new(tools: SessionTools, programs: ProgramRunner) -> Self {
        let delivery = AgentMessageDelivery {
            tools,
            conversations: Arc::default(),
        };

        Self {
            queues: WriterQueues::new(delivery.clone(), programs),
            delivery,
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
            &self.delivery.tools.events,
            &self.delivery.tools.images,
            &FounderMessage {
                founder_desk_id: founder_desk_id.to_owned(),
                text: text.to_owned(),
                images: images.to_vec(),
                conversation_id: Some(agent_id.to_owned()),
            },
        )?;
        let message = AgentMessage {
            text: text.to_owned(),
            images: images.to_vec(),
        };
        if self.queues.has_queue(agent_id) {
            self.queues.submit(agent_id, message);
        } else {
            self.delivery.deliver(agent_id, &message);
        }

        Ok(())
    }
}
