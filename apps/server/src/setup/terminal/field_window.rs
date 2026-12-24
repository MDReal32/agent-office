use ratatui::text::Span;

/// The part of an answer that fits in `width` columns with the cursor in sight, and the column the
/// cursor is at. The cursor itself may stand after the last character, so one column stays free.
pub fn field_window(characters: &[char], cursor: usize, width: u16) -> (String, u16) {
    let columns = |characters: &[char]| Span::raw(characters.iter().collect::<String>()).width();
    let width = usize::from(width.max(2)) - 1;
    let start = (0..=cursor)
        .find(|start| columns(&characters[*start..cursor]) <= width)
        .unwrap_or(cursor);
    let end = (cursor..=characters.len())
        .rev()
        .find(|end| columns(&characters[start..*end]) <= width)
        .unwrap_or(cursor);
    let column = u16::try_from(columns(&characters[start..cursor])).unwrap_or(u16::MAX);

    (characters[start..end].iter().collect(), column)
}

#[cfg(test)]
mod tests {
    use super::field_window;

    fn window(text: &str, cursor: usize, width: u16) -> (String, u16) {
        field_window(&text.chars().collect::<Vec<_>>(), cursor, width)
    }

    #[test]
    fn shows_an_answer_that_fits_whole() {
        assert_eq!(window("abc", 1, 10), ("abc".to_owned(), 1));
        assert_eq!(window("", 0, 10), (String::new(), 0));
    }

    #[test]
    fn follows_the_cursor_through_a_longer_answer() {
        assert_eq!(window("abcdefgh", 8, 5), ("efgh".to_owned(), 4));
        assert_eq!(window("abcdefgh", 0, 5), ("abcd".to_owned(), 0));
        assert_eq!(window("abcdefgh", 5, 5), ("bcde".to_owned(), 4));
    }

    #[test]
    fn counts_a_wide_character_as_two_columns() {
        assert_eq!(window("日本語", 3, 5), ("本語".to_owned(), 4));
    }
}
