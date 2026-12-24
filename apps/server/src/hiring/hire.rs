use crate::floor_plan::pull_request_link::PullRequestLink;
use crate::roster::roster_agent::RosterAgent;
use crate::roster::roster_room::RosterRoom;

/// A new agent whose pull request is open: it waits on the floor plan until the pull request is
/// merged and its file is in the workspace. `room` is the room the pull request adds its department
/// to, None when it changes none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hire {
    pub agent: RosterAgent,
    pub room: Option<RosterRoom>,
    pub pull_request: PullRequestLink,
}
