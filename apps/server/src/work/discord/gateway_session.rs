/// A session with Discord's gateway, which can be taken up again after a break without losing a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GatewaySession {
    pub id: String,
    pub resume_url: String,
    /// The number of the last event of it.
    pub sequence: Option<u64>,
}
