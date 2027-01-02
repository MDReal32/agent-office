use std::time::Duration;

/// The desk the owner's messages come from while nobody has signed in to the office yet.
pub const UNKNOWN_OWNER: &str = "owner";

/// What the names of messages written in the office start with.
pub const OFFICE_SOURCE: &str = "office-";

/// How often the office looks for what became due, such as news after an hour.
pub const POST_LOOK: Duration = Duration::from_secs(5);
