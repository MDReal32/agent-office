use super::queue_place::QueuePlace;

/// What the owner wants, once a message is understood. A project is None when the message names none,
/// and an id when it names no feature. Merging to the base branch, releasing to production, deleting
/// data and giving permissions are no commands: nobody can ask the office for them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OwnerCommand {
    NewTask {
        project: Option<String>,
        text: String,
    },
    Status,
    /// The rest of a message that was too long.
    Details,
    Pause(Option<i64>),
    Resume(Option<i64>),
    Cancel(Option<i64>),
    Place {
        id: Option<i64>,
        place: QueuePlace,
    },
    Rule {
        project: Option<String>,
        text: String,
    },
    /// Something only to answer.
    Reply(String),
}

impl OwnerCommand {
    /// Whether it waits for the network, so it must not hold up a word such as “pause”.
    pub fn is_slow(&self) -> bool {
        matches!(self, Self::Rule { .. })
    }
}
