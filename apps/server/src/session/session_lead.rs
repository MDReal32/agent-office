/// The session's main thread: PM, whose chat has no conversation id, or an agent a founder writes to
/// directly, whose conversation is named by the agent's id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionLead {
    pub actor_id: String,
    pub conversation_id: Option<String>,
}
