use super::agent_draft_request::AgentDraftRequest;
use super::roster_agent::RosterAgent;
use super::roster_room::RosterRoom;
use crate::company::company_facts::CompanyFacts;

/// What Claude is told when shaping an agent: the conversation and the agent so far, the office's
/// rooms and its other agents, where the company is, and the workspace's own `CLAUDE.md`, None when it has none.
#[derive(Debug, Clone)]
pub struct AgentDraftContext<'a> {
    pub request: &'a AgentDraftRequest,
    pub rooms: &'a [RosterRoom],
    pub agents: &'a [RosterAgent],
    pub coordinator: &'a str,
    pub company: &'a CompanyFacts,
    pub company_brief: Option<&'a str>,
    pub project_notes: Option<&'a str>,
}
