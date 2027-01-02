use crate::messages::message_image::MessageImage;

/// `founder_desk_id` is the desk of the founder who wrote the message, such as `founder-octocat`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FounderMessage {
    pub founder_desk_id: String,
    pub text: String,
    pub images: Vec<MessageImage>,
    pub conversation_id: Option<String>,
}
