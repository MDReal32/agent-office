use serde::Serialize;

use super::coordination::Coordination;
use super::occupant_kind::OccupantKind;
use super::person::Person;
use super::pull_request_link::PullRequestLink;

/// `department` is the department an agent's file names, None for a person and for an agent that
/// belongs to none. It differs from `room_id`, since a room holds departments. `person` is the person
/// an agent is played as. `hiring` is the pull request that adds a new agent, set only while the agent
/// waits for it to be merged and pulled. `coordination` is set for a coordinator alone.
/// `repository` is the repository of a home an agent belongs to, whose name its id starts with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Occupant {
    pub id: String,
    pub kind: OccupantKind,
    pub room_id: String,
    pub department: Option<String>,
    pub person: Option<Person>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hiring: Option<PullRequestLink>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coordination: Option<Coordination>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
}
