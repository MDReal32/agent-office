use std::time::Duration;

/// With the project's name after it, where its release pull request is kept.
pub const RELEASE_KEY: &str = "release:";

/// With the project's name after it, the last day the owner heard of its release.
pub const REPORTED_DAY_KEY: &str = "reported-day:";

/// How long the office waits after a release that couldn't be opened.
pub const RELEASE_RETRY: Duration = Duration::from_mins(10);

/// What GitHub takes in a pull request, with room to spare.
pub const RELEASE_TEXT_LENGTH: usize = 60_000;

pub const SCREENSHOTS_PER_FEATURE: usize = 12;
