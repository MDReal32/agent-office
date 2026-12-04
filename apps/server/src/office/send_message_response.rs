use serde::Serialize;

/// The conversation the message went to: an agent's id, or None for PM's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SendMessageResponse {
    pub conversation_id: Option<String>,
}
