use serde::Serialize;

/// `conversation_id` is None for the chat with PM, and otherwise the desk id of the Claude Code
/// session outside the office the message was said in, such as `session-464ad7ab`. `image_ids` name
/// the images sent with it, which the office serves at `images/<id>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessageEvent {
    pub actor_id: String,
    pub text: String,
    pub conversation_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_ids: Option<Vec<String>>,
}
