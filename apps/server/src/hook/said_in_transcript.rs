/// What a session said to the person it works for, with the id of the message it said it in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaidInTranscript {
    pub message_id: String,
    pub text: String,
}
