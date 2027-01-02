/// How many of the last messages in the office's own conversations are kept for the next start.
pub const CHAT_HISTORY_LIMIT: i64 = 1000;

/// How many of the last messages in the sessions outside the office are kept, a limit of their own so
/// they never push the office's conversations out.
pub const SESSION_CHAT_HISTORY_LIMIT: i64 = 500;

/// The length of an image id's hash: a SHA-256 in hex.
pub const CHAT_IMAGE_HASH_LENGTH: usize = 64;
