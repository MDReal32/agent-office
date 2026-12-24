/// Whether nothing of `text` shows: it is empty, or only spaces, control and zero-width characters.
pub fn is_blank(text: &str) -> bool {
    text.chars().all(|letter| {
        letter.is_whitespace()
            || letter.is_control()
            || matches!(letter, '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{2060}'..='\u{2064}' | '\u{feff}')
    })
}

#[cfg(test)]
mod tests {
    use super::is_blank;

    #[test]
    fn takes_text_that_shows_nothing_for_blank() {
        assert!(is_blank(""));
        assert!(is_blank(" \t\n"));
        assert!(is_blank("\u{200b}\u{feff}"));
        assert!(!is_blank("a\u{200b}"));
        assert!(!is_blank("Ləman"));
    }
}
