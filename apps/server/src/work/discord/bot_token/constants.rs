/// The folder in the office's home folder with a lock for each bot token an office on this computer
/// uses, and beside it a file that says which office holds it.
pub const TOKEN_LOCKS_DIRECTORY: &str = "discord";

pub const LOCK_EXTENSION: &str = "lock";

pub const HOLDER_EXTENSION: &str = "office";

/// What the owner is told about when the bot stays off Discord for this run.
pub const BOT_TAKEN: &str = "discord-bot-taken";
