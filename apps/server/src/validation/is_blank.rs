use super::is_hidden_letter::is_hidden_letter;

/// Whether nothing of `text` shows: it is empty, or only spaces, control characters and others that
/// are drawn as nothing.
pub fn is_blank(text: &str) -> bool {
    text.chars()
        .all(|letter| letter.is_whitespace() || is_hidden_letter(letter))
}

#[cfg(test)]
mod tests {
    use super::is_blank;

    #[test]
    fn takes_text_that_shows_nothing_for_blank() {
        assert!(is_blank(""));
        assert!(is_blank(" \t\n"));
        assert!(is_blank("\u{200b}\u{feff}"));
        assert!(is_blank("\u{202e}\u{2800}\u{3164}\u{115f}\u{e0020}"));
        assert!(!is_blank("a\u{200b}"));
        assert!(!is_blank("Ləman"));
    }
}
