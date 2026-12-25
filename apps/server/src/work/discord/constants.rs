use std::time::Duration;

pub const TOKEN_VARIABLE: &str = "DISCORD_BOT_TOKEN";
pub const OWNER_VARIABLE: &str = "DISCORD_OWNER_ID";

/// The one private channel the bot also listens in, and then answers in. Without it, it is all direct
/// messages.
pub const CHANNEL_VARIABLE: &str = "DISCORD_CHANNEL_ID";

pub const DISCORD_API: &str = "https://discord.com/api/v10";
pub const GATEWAY_QUERY: &str = "/?v=10&encoding=json";

/// Discord asks every bot for this form of name.
pub const DISCORD_USER_AGENT: &str = concat!(
    "DiscordBot (https://www.npmjs.com/package/agent-office, ",
    env!("CARGO_PKG_VERSION"),
    ")"
);

pub const INTENT_GUILD_MESSAGES: u64 = 1 << 9;
pub const INTENT_DIRECT_MESSAGES: u64 = 1 << 12;
/// Without it a channel's messages come without their text. Whoever owns the bot has to allow it.
pub const INTENT_MESSAGE_CONTENT: u64 = 1 << 15;

/// Discord takes 2000 characters, and a code point outside the first plane may count twice.
pub const MESSAGE_LIMIT: usize = 1900;

pub const HISTORY_PAGE: usize = 100;

/// Shows no previews of links.
pub const SUPPRESS_EMBEDS: u64 = 1 << 2;

/// The newest message seen in a channel, by the channel's id, to find what came while the office was away.
pub const SEEN_MESSAGE: &str = "discord-seen:";

pub const ANSWER_TIMEOUT: Duration = Duration::from_secs(15);

/// How long the office waits before it connects again, at first and at most.
pub const RECONNECT_WAIT: Duration = Duration::from_secs(1);
pub const RECONNECT_WAIT_LIMIT: Duration = Duration::from_mins(2);

/// A connection that held this long counts as good, and the next wait is short again.
pub const GOOD_CONNECTION: Duration = Duration::from_mins(1);

/// How often a session is taken up again before a new one is started.
pub const RESUME_TRIES: u32 = 3;

/// How long the office waits when Discord doesn't let the bot write to the owner.
pub const FORBIDDEN_WAIT: Duration = Duration::from_mins(5);

/// Closing with 1000 or 1001 would end the session, which the office takes up again.
pub const CLOSE_TO_RESUME: u16 = 4000;
