/// How many characters a message to the owner has at most. The rest is offered.
pub const MESSAGE_LENGTH: usize = 1000;

pub const DETAILS_OFFER: &str = "\n\nThere's more. Say “details” if you want it.";

/// What the last cut message left out.
pub const UNTOLD_REST: &str = "untold-rest";

/// How many characters of what the owner wrote in the office are quoted in Discord.
pub const QUOTE_LENGTH: usize = 200;

/// How many seconds after the owner's last message an answer waits for the others, so they come as
/// one. A longer turn of the coordinator's holds up nothing else.
pub const ANSWER_PATIENCE: i64 = 60;

/// When news last went out.
pub const LAST_NEWS: &str = "last-news";

/// The message being sent, so a second try after a lost answer sends the same one.
pub const SENDING_ATTEMPT: &str = "sending-attempt";

/// How many seconds a second try counts as the same message, which Discord then drops as a double.
pub const ATTEMPT_LIFETIME: i64 = 120;

/// The messages whose text shows how far their features are.
pub const PROGRESS_MESSAGES: &str = "progress-messages";

/// How many seconds lie at least between two edits of one message.
pub const PROGRESS_WAIT: i64 = 60;

/// How many messages show progress at most, the newest ones.
pub const PROGRESS_LIMIT: usize = 20;

/// How long a message may grow, below the 2000 characters Discord takes.
pub const PROGRESS_MESSAGE_LENGTH: usize = 1900;

pub const PLAN_LENGTH: usize = 300;

pub const PROGRESS_LENGTH: usize = 200;

/// How many unsent notes are kept.
pub const NOTE_LIMIT: usize = 200;
