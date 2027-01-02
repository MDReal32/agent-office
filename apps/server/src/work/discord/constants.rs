use std::time::Duration;

pub const DISCORD_API: &str = "https://discord.com/api/v10";
pub const GATEWAY_QUERY: &str = "/?v=10&encoding=json";

/// Discord asks every bot for this form of name.
pub const DISCORD_USER_AGENT: &str = concat!(
    "DiscordBot (https://www.npmjs.com/package/agent-office, ",
    env!("CARGO_PKG_VERSION"),
    ")"
);

pub const INTENT_SERVER_MESSAGES: u64 = 1 << 9;
pub const INTENT_SERVER_TYPING: u64 = 1 << 11;
pub const INTENT_DIRECT_MESSAGES: u64 = 1 << 12;
pub const INTENT_DIRECT_MESSAGE_TYPING: u64 = 1 << 14;

/// When Discord's ids start counting, in milliseconds, and where in an id the time begins.
pub const DISCORD_EPOCH: i64 = 1_420_070_400_000;
pub const TIME_SHIFT: u32 = 22;

/// What Discord answers about a channel, a thread, a message or a role that was deleted.
pub const DELETED: [u64; 3] = [10003, 10008, 10011];

/// What Discord answers when a message has a thread already.
pub const ALREADY_THERE: u64 = 160_004;

pub const NOTHING_TO_READ: &str =
    "I can't open that one, sorry. I read text and pictures, up to about 4 MB each. Can you write it?";

/// How often the office looks for what became due, such as news after an hour.
pub const SEND_LOOK: Duration = Duration::from_secs(5);

/// How long the office waits after something that couldn't be sent, at first and at most.
pub const SEND_RETRY: Duration = Duration::from_secs(5);
pub const SEND_RETRY_LIMIT: Duration = Duration::from_mins(5);

/// How long an answer takes at least before the bot is shown typing, and how often that is repeated:
/// Discord shows it for ten seconds.
pub const TYPING_DELAY: Duration = Duration::from_secs(1);
pub const TYPING_EVERY: Duration = Duration::from_secs(8);

/// How many seconds a connection may be gone without the owner missing anything.
pub const SHORT_BREAK: i64 = 60;

pub const HISTORY_PAGE: usize = 100;

/// Shows no previews of links.
pub const SUPPRESS_EMBEDS: u64 = 1 << 2;

/// Shows a message without a notification.
pub const SUPPRESS_NOTIFICATIONS: u64 = 1 << 12;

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

/// How long the office waits when Discord says it has to, but not for how long.
pub const UNREASONED_WAIT: Duration = Duration::from_secs(5);

/// How long the office waits when Discord doesn't let the bot write to the owner.
pub const FORBIDDEN_WAIT: Duration = Duration::from_mins(5);

/// Closing with 1000 or 1001 would end the session, which the office takes up again.
pub const CLOSE_TO_RESUME: u16 = 4000;
