/// What an agent is shown of a thread, and up to which message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadView {
    pub text: String,
    pub last_id: i64,
}
