use std::time::Duration;

/// How often the office asks whether there is a newer version of it.
pub const LOOK_EVERY: Duration = Duration::from_secs(120);

/// How long a build may take.
pub const BUILD_TIMEOUT: Duration = Duration::from_secs(60 * 60);

/// How often a version is tried before the office gives it up, and how many seconds lie between: the
/// first tries may only have lacked the network.
pub const MOST_TRIES: u32 = 3;

pub const RETRY_SECONDS: i64 = 600;

/// How long the office lets the coordinator finish an answer before it is replaced.
pub const ANSWER_PATIENCE: Duration = Duration::from_secs(5 * 60);

/// How long being replaced may take. An office that is still there after that goes on.
pub const REPLACE_PATIENCE: Duration = Duration::from_secs(180);

/// How long a new version must stay open to count as working.
pub const TRIAL: Duration = Duration::from_secs(10);

pub const TRIAL_POLL: Duration = Duration::from_millis(250);

/// What became of the newest commit, in the office's database.
pub const UPDATE_ATTEMPT: &str = "update-attempt";

/// In the office's run folder: what the version that opens next tells the owner.
pub const UPDATE_NOTE_FILE_NAME: &str = "update.json";

pub const UPDATE_LOG_FILE_NAME: &str = "update.log";

/// Beside a project's hub: the clone the office is built in, and the versions it built.
pub const SOURCE_FOLDER: &str = "update/source";

pub const VERSIONS_FOLDER: &str = "update/versions";

/// How many of them stay, so there is always one to go back to.
pub const KEPT_VERSIONS: usize = 3;

/// Tells the build which commit it is of, so that the version knows itself.
pub const COMMIT_VARIABLE: &str = "AGENT_OFFICE_COMMIT";

/// What a note about updates is about.
pub const UPDATE_TOPIC: &str = "update";

/// The link in the office's folder in the home that always names the newest version.
pub const NEWEST_LINK: &str = "agent-office";
