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

/// What Claude Code says of a window or a plan that is almost full.
pub const WARNED: &str = "allowed_warning";

/// How Claude Code marks the refusal of a model that is only paid for with usage credits.
pub const CREDITS_REQUIRED: &str = "credits_required";

/// The lowest and the highest percentage the owner can have the office stop at.
pub const LOWEST_STOP: u8 = 75;
pub const HIGHEST_STOP: u8 = 100;

/// How far below the stop, in percent, the office takes no new jobs any more and only finishes what it began.
pub const NEW_JOBS_MARGIN: u8 = 5;

/// The highest percentage running work goes on to after a stop the owner chose below it.
pub const CHOSEN_PAUSE_LIMIT: u8 = 98;

/// Where the store keeps the stops the owner chose.
pub const CHOSEN_STOPS: &str = "chosen-stops";

/// Where the store keeps the hours in which the whole five-hour window may be used.
pub const FULL_HOURS: &str = "full-hours";
