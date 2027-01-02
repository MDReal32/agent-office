use super::constants::QUOTE_LENGTH;
use crate::work::text::shorten::shorten;

/// What the owner wrote in the office, as a quote above its answer in Discord.
pub fn quote_lines(text: &str) -> String {
    shorten(text, QUOTE_LENGTH)
        .lines()
        .map(|line| format!("> {line}"))
        .collect::<Vec<_>>()
        .join("\n")
}
