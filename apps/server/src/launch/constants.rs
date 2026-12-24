use std::time::Duration;

/// How long a stopping office finishes the requests it is answering before it ends anyway.
pub const SHUTDOWN_GRACE: Duration = Duration::from_secs(5);
