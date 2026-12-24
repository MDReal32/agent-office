use serde::Serialize;

use super::agent_draft::AgentDraft;

/// An agent an agent of the office, such as HR, proposes for the founders to check and save from the
/// page. `existing` is the id of the saved agent it changes, None for a new one, and `note` what the
/// proposer says about it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentProposal {
    pub id: String,
    pub proposed_by: String,
    pub note: String,
    pub existing: Option<String>,
    pub draft: AgentDraft,
}
