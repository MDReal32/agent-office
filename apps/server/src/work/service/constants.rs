use std::time::Duration;

/// How often the office looks for work, beside when something happens.
pub const TICK: Duration = Duration::from_secs(10);

/// Whether the owner paused the work.
pub const PAUSED: &str = "paused";

/// Whether the owner knows that the work waits for the plan's usage.
pub const TOLD_OF_LIMITS: &str = "told-of-limits";

/// What a note about the plan's limits is about.
pub const LIMITS_TOPIC: &str = "limits";

/// How long another service, such as the task platform, has to answer.
pub const HTTP_TIMEOUT: Duration = Duration::from_secs(30);
