use super::queue_place::QueuePlace;
use super::work_target::WorkTarget;
use crate::work::discord::server::server_choice::ServerChoice;

/// What the owner wants, once a message is understood. A project is None when the message names none,
/// and an id when it names no feature. Merging to the base branch, releasing to production, deleting
/// data and giving permissions are no commands: nobody can ask the office for them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OwnerCommand {
    NewTask {
        project: Option<String>,
        text: String,
    },
    /// How everything is, or one project.
    Status(Option<String>),
    /// The rest of a message that was too long.
    Details,
    Pause(WorkTarget),
    Resume(WorkTarget),
    Cancel(Option<i64>),
    Place {
        target: WorkTarget,
        place: QueuePlace,
    },
    Rule {
        project: Option<String>,
        text: String,
    },
    /// What to do about the Discord server the bot keeps off.
    ServerAnswer(ServerChoice),
    /// Take out of the Discord server what the office doesn't use. Only what holds nothing is deleted,
    /// and the rest moves into the archive.
    CleanServer,
}

impl OwnerCommand {
    /// Whether it waits for the network, so it must not hold up a word such as “pause”.
    pub fn is_slow(&self) -> bool {
        matches!(self, Self::Rule { .. })
    }
}
