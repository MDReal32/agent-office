use crate::activity::constants::MAX_ACTIVITY_TEXT_LENGTH;

/// The start of a text, as much as the office accepts of one, which it counts in UTF-16 code units.
pub fn cut_text(text: &str) -> &str {
    let mut length = 0;
    let end = text
        .char_indices()
        .find(|(_, character)| {
            length += character.len_utf16();
            length > MAX_ACTIVITY_TEXT_LENGTH
        })
        .map_or(text.len(), |(index, _)| index);

    &text[..end]
}

#[cfg(test)]
mod tests {
    use super::cut_text;
    use crate::activity::constants::MAX_ACTIVITY_TEXT_LENGTH;

    #[test]
    fn cuts_to_what_the_office_accepts_and_never_inside_a_character() {
        assert_eq!(cut_text("short"), "short");
        assert_eq!(cut_text(&"a".repeat(MAX_ACTIVITY_TEXT_LENGTH + 10)).len(), 20_000);

        let emoji = format!("a{}", "🙂".repeat(MAX_ACTIVITY_TEXT_LENGTH));
        assert_eq!(cut_text(&emoji).encode_utf16().count(), MAX_ACTIVITY_TEXT_LENGTH - 1);
    }
}
