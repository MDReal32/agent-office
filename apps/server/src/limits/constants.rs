use std::time::Duration;

/// How long a reading is shared before a running session is asked again.
pub const LIMITS_CACHE: Duration = Duration::from_secs(30);

/// How long a reading is kept while no session runs, since asking then starts Claude Code just for it.
pub const IDLE_LIMITS_CACHE: Duration = Duration::from_mins(10);

pub const LIMITS_TIMEOUT: Duration = Duration::from_secs(20);
