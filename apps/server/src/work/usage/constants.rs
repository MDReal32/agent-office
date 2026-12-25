/// How long a window's reading counts. An older one says nothing.
pub const READING_MAX_AGE: i64 = 10 * 60;

/// How old a reading gets while agents work before the office asks for another.
pub const READING_REFRESH_AGE: i64 = 2 * 60;

/// How long the office waits before it asks again after a reading that failed.
pub const FAILED_READING_PAUSE: i64 = 60;

/// How long the office pauses after a limit was hit that didn't say when it ends.
pub const UNKNOWN_LIMIT_PAUSE: i64 = 30 * 60;

/// How often the office looks again while it is paused, since a limit may end early.
pub const PAUSED_RECHECK_AGE: i64 = 30 * 60;

/// The model the office asks for one word when a window can't be read any other way.
pub const PROBE_MODEL: &str = "haiku";

pub const PROBE_PROMPT: &str = "Answer with the word: ok";

/// What Claude Code says of a window or a plan nothing more fits in.
pub const REJECTED: &str = "rejected";

pub const WARNED: &str = "allowed_warning";
