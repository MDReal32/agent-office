/// The text's first lines, as many as fit in `limit` characters, with a word on the rest.
pub fn cut_lines(text: &str, limit: usize) -> String {
    const REST: &str = "\n\n(The rest is too long to show here.)";
    if text.chars().count() <= limit {
        return text.to_owned();
    }
    let room = limit.saturating_sub(REST.len());
    let start: String = text.chars().take(room).collect();
    let end = start.rfind('\n').unwrap_or(start.len());

    format!("{}{REST}", start[..end].trim_end())
}

#[cfg(test)]
mod tests {
    use super::cut_lines;

    #[test]
    fn keeps_whole_lines() {
        assert_eq!(cut_lines("a\nb", 10), "a\nb");
        assert_eq!(
            cut_lines(&format!("first\nsecond {}", "ə".repeat(90)), 60),
            "first\n\n(The rest is too long to show here.)"
        );
    }
}
