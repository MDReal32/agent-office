pub const PROJECT_PREPARATIONS: &str = "project-preparations";

/// What a preparation does today. A higher number has every project prepared anew.
pub const PREPARATION_VERSION: u32 = 1;

/// How often the office tries before it leaves a project to its first task, until its next start.
pub const PREPARATION_TRIES: u32 = 3;

/// How many seconds lie before the next try, times the tries so far.
pub const PREPARATION_RETRY: i64 = 60;

pub const REASON_LENGTH: usize = 300;
