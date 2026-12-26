use super::constants::{DISCORD_EPOCH, TIME_SHIFT};

/// When something in Discord was made, in seconds, which its id tells.
pub fn snowflake_time(id: u64) -> i64 {
    let milliseconds = i64::try_from(id >> TIME_SHIFT).unwrap_or(i64::MAX - DISCORD_EPOCH) + DISCORD_EPOCH;

    milliseconds / 1000
}
