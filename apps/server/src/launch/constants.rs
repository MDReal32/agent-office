use std::time::Duration;

/// How long a stopping office finishes the requests it is answering before it ends anyway.
pub const SHUTDOWN_GRACE: Duration = Duration::from_secs(5);

/// The folder of a workspace's running office, relative to the workspace's root.
pub const RUN_DIRECTORY: &str = ".claude/office/run";

pub const LOCK_FILE_NAME: &str = "lock";

pub const PROCESS_ID_FILE_NAME: &str = "pid";

/// What the plugin's hook reads to find the open office: the office's address, its executable
/// and the key its reports need, a line each. It is there only while the office is, so sessions without
/// an office start no program.
pub const HOOK_TARGET_FILE_NAME: &str = "hook";

pub const LOG_FILE_NAME: &str = "office.log";

/// How long `agent-office start` waits for the office to open, and `agent-office stop` for it to end.
pub const START_TIMEOUT: Duration = Duration::from_secs(30);

pub const STOP_TIMEOUT: Duration = Duration::from_secs(10);

/// How often either of them looks.
pub const LAUNCH_POLL: Duration = Duration::from_millis(50);

/// How many of the log's last lines say why an office ended before it opened.
pub const LOG_TAIL_LINES: usize = 10;
