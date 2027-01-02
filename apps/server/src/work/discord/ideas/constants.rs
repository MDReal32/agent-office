use std::time::Duration;

/// The forum the ideas' posts are in. Another one starts without posts.
pub const IDEAS_FORUM: &str = "discord-ideas-forum";

/// What the buttons under an idea are called when they come back pressed.
pub const APPROVE: &str = "approve-idea";
pub const REJECT: &str = "reject-idea";

/// Discord's numbers for a row of buttons, a button, and its colours.
pub const BUTTON_ROW: u64 = 1;
pub const BUTTON: u64 = 2;
pub const BUTTON_GREY: u64 = 2;
pub const BUTTON_GREEN: u64 = 3;
pub const BUTTON_RED: u64 = 4;

/// Discord's numbers for a pressed button and for the answers to it.
pub const BUTTON_CLICK: u64 = 3;
pub const ANSWER_PRIVATELY: u64 = 4;
pub const UPDATE_MESSAGE: u64 = 7;
pub const ONLY_FOR_YOU: u64 = 1 << 6;

/// How long Discord waits for the answer to a pressed button.
pub const CLICK_PATIENCE: Duration = Duration::from_secs(3);

/// After how many seconds the office looks again whether every open idea can still be decided on.
pub const REVIEW_EVERY: i64 = 60 * 60;

/// How many tags Discord lets a post have.
pub const TAG_LIMIT: usize = 5;

/// How many seconds before its time a post may be put away and still count as put away by Discord.
pub const REST_MARGIN: i64 = 60 * 60;
