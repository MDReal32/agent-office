/// How often a task may fail before it gets its one last try with a fresh agent.
pub const FAILURES_BEFORE_LAST_TRY: u32 = 3;

/// How long a failed task waits before its next try, per failure, so a machine that is offline doesn't
/// use up every try at once.
pub const FAILURE_PAUSE: i64 = 60;
