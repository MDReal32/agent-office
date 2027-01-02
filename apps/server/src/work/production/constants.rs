use std::time::Duration;

/// How often each product is looked at.
pub const LOOK_EVERY: Duration = Duration::from_secs(60);

pub const PAGE_TIMEOUT: Duration = Duration::from_secs(20);

/// A page that is practically always up. When it doesn't answer either, this computer is offline.
pub const LINE_CHECK_URL: &str = "https://github.com";
