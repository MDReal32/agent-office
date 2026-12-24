/// Whether nothing of `text` shows: it is empty, or only spaces, control characters and others that
/// are drawn as nothing.
pub fn is_blank(text: &str) -> bool {
    text.chars().all(|letter| {
        letter.is_whitespace()
            || letter.is_control()
            || matches!(
                letter,
                '\u{ad}' | '\u{34f}' | '\u{115f}' | '\u{1160}' | '\u{180b}'..='\u{180e}'
                    | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}'
                    | '\u{2800}' | '\u{3164}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}'
                    | '\u{e0000}'..='\u{e0fff}'
            )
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
        assert!(is_blank("\u{202e}\u{2800}\u{3164}\u{115f}\u{e0020}"));
        assert!(!is_blank("a\u{200b}"));
        assert!(!is_blank("Ləman"));
    }
}
