/// Which thread shows which feature, and how far they are written.
pub const THREAD_BOOK: &str = "discord-threads";

/// The owner's words in the threads the office hasn't gone by yet.
pub const OWNER_WORDS: &str = "discord-owner-words";

/// When the owner was last told that Discord hides their words in the threads from the bot.
pub const TOLD_OF_HIDDEN_WORDS: &str = "discord-told-of-hidden-words";

/// After how many seconds they are told again, when they still write there.
pub const HIDDEN_WORD_REMINDER: i64 = 24 * 60 * 60;

pub const PUBLIC_THREAD: u64 = 11;

pub const THREAD_NAME_LIMIT: usize = 100;

/// After how many minutes without a word Discord puts a thread away: a week, the longest it allows.
pub const THREAD_REST: u64 = 7 * 24 * 60;

pub const OWNER_NAME: &str = "Owner";
