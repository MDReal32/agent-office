use serde::Serialize;

/// How a project's queue stands, in one word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProjectState {
    /// An agent is at work in it.
    Working,
    /// The owner put it on hold.
    Paused,
    /// It has work, which waits until the plan has room again.
    WaitingForLimit,
    /// It has work that waits for its turn, an answer or a deployment.
    Queued,
    /// All it has left waits for the owner.
    Blocked,
    Idle,
}
