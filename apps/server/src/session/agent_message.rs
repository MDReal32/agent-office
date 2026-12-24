use crate::messages::message_image::MessageImage;

/// What a founder wrote to an agent, on its way to the agent's conversation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentMessage {
    pub text: String,
    pub images: Vec<MessageImage>,
}
