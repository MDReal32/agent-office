use serde::Deserialize;

/// Who a hook call came from: the session, and the subagent in it when the call came from one.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ActivitySource {
    pub session_id: String,
    pub agent_id: Option<String>,
    pub agent_type: Option<String>,
}
