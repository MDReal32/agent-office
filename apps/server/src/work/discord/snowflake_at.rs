use super::constants::{DISCORD_EPOCH, TIME_SHIFT};

/// The smallest id a message sent at this time, in seconds, can have.
pub fn snowflake_at(seconds: i64) -> u64 {
    let milliseconds = (seconds * 1000 - DISCORD_EPOCH).max(0);

    milliseconds.unsigned_abs() << TIME_SHIFT
}

#[cfg(test)]
mod tests {
    use super::snowflake_at;

    #[test]
    fn matches_the_example_in_discords_documentation() {
        let id = 175_928_847_299_117_063;

        assert!(snowflake_at(1_462_015_105) <= id && id < snowflake_at(1_462_015_106));
    }
}
