use std::time::Duration;

/// What the office made in the server.
pub const SERVER_PLACES: &str = "discord-server";

pub const TEXT_CHANNEL: u64 = 0;
pub const FORUM_CHANNEL: u64 = 15;

pub const TASKS_CHANNEL: &str = "tasks";
pub const TASKS_TOPIC: &str =
    "One thread per task, where the agents talk while they work. Your word ends any discussion.";

pub const IDEAS_CHANNEL: &str = "ideas";
pub const IDEAS_TOPIC: &str = "One post per idea. The buttons make it a task or close it, and a comment with something better gets a new version.";

pub const APPROVED_TAG: &str = "Approved";
pub const REJECTED_TAG: &str = "Rejected";

/// The webhook through which the agents speak under their own names.
pub const WEBHOOK_NAME: &str = "Agent office";

/// How long the office waits before it tries again to prepare the server, at first and at most.
pub const PREPARE_RETRY: Duration = Duration::from_secs(5);
pub const PREPARE_RETRY_LIMIT: Duration = Duration::from_mins(10);
