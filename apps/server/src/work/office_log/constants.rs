/// The MCP server that gives a session the office's log.
pub const LOG_SERVER: &str = "log";

pub const READ_LOG: &str = "read_log";

pub const READ_LOG_DESCRIPTION: &str = "Reads the office's own log: what went wrong in the office itself, such as a request of its page that failed, a step that broke off, or Discord out of reach. Use it before you explain or pass on a failure somebody saw in the office, so you name the cause and don't guess. It says nothing about the apps the projects build.";

/// How many of the newest entries that fit are read at once.
pub const SHOWN_ENTRIES: usize = 30;

/// How much of an entry is shown.
pub const ENTRY_LENGTH: usize = 700;

pub const NO_ENTRIES: &str = "The log has nothing like that.";
