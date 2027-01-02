use std::time::Duration;

pub const AGENT_FILE_EXTENSION: &str = "md";

pub const LOBBY_ROOM_ID: &str = "lobby";

pub const FOUNDERS_ROOM_ID: &str = "founders";

/// How many desks visitors have at once: the sessions outside the office, and the agents the workspace
/// doesn't describe. One more takes the desk of whoever has shown no work the longest.
pub const VISITOR_DESKS_MAX: usize = 50;

/// A Claude Code session outside the office sits at a desk whose id is this prefix and the start of
/// the session's id, such as `session-464ad7ab`, `SESSION_DESK_PREFIX` in `@agent-office/api`.
pub const SESSION_DESK_PREFIX: &str = "session-";

/// How often the office looks whether the workspace's rooms and agents were changed.
pub const WORKSPACE_LOOK_INTERVAL: Duration = Duration::from_secs(10);
