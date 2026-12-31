use std::time::Duration;

/// How long a stopping office finishes the requests it is answering before it ends anyway.
pub const SHUTDOWN_GRACE: Duration = Duration::from_secs(5);

pub const LOCK_FILE_NAME: &str = "lock";

pub const PROCESS_ID_FILE_NAME: &str = "pid";

/// Holds the open office's name, by which the plugin's hook finds its file among the `OFFICES_DIRECTORY`.
/// It is there only while the office is, so sessions without an office start no program.
pub const OFFICE_NAME_FILE_NAME: &str = "hook";

/// The folder in the office's home folder with a file for each open office on the machine: its address,
/// its executable and the key its reports need, a line each. The hook runs that executable, so it is
/// never read from the workspace, whose files a repository may bring.
pub const OFFICES_DIRECTORY: &str = "offices";

/// Enough that no repository can guess the name of an open office.
pub const OFFICE_NAME_BYTES: usize = 16;

pub const LOG_FILE_NAME: &str = "office.log";

/// How many bytes the log may have at a start before it is put aside, for weeks of an office at work.
pub const LOG_LIMIT: u64 = 1024 * 1024;

/// How long `agent-office start` waits for the office to open, and `agent-office stop` for it to end.
pub const START_TIMEOUT: Duration = Duration::from_secs(30);

pub const STOP_TIMEOUT: Duration = Duration::from_secs(10);

/// How often either of them looks.
pub const LAUNCH_POLL: Duration = Duration::from_millis(50);

/// How many of the log's last lines say why an office ended before it opened.
pub const LOG_TAIL_LINES: usize = 10;

/// Holds, in the office's folder in the home, a folder for each workspace whose office works by itself.
pub const WORK_DIRECTORY: &str = "work";
