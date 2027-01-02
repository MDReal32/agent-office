/// The text a session last said in its current turn, by the id of the assistant message it came in,
/// or None for the id when it was read back from the chat history, which keeps no message ids.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaidText {
    pub message_id: Option<String>,
    pub text: String,
}
