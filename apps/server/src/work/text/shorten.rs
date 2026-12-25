use super::one_line::one_line;

/// The text on one line of at most `limit` characters.
pub fn shorten(text: &str, limit: usize) -> String {
    let line = one_line(text);
    if line.chars().count() <= limit {
        return line;
    }
    let start: String = line.chars().take(limit.saturating_sub(1)).collect();

    format!("{}…", start.trim_end())
}

#[cfg(test)]
mod tests {
    use super::shorten;

    #[test]
    fn keeps_a_short_text_and_cuts_a_long_one() {
        assert_eq!(shorten("a\n b", 10), "a b");
        assert_eq!(shorten("əəəə əəəə", 6), "əəəə…");
    }
}
