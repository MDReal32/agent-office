use ratatui::text::Span;

/// Breaks `text` into lines of at most `width` columns, at a space where there is one, and leaves a
/// text that fits as it is.
pub fn wrap_text(text: &str, width: u16) -> Vec<String> {
    let width = usize::from(width.max(1));
    let mut lines = Vec::new();
    let mut line = String::new();
    for character in text.chars() {
        line.push(character);
        let is_alone = line.len() == character.len_utf8();
        if is_alone || Span::raw(line.as_str()).width() <= width {
            continue;
        }
        let space = line.trim_end().rfind(' ').filter(|index| *index > 0);
        let split_at = space.map_or(line.len() - character.len_utf8(), |index| index + 1);
        let rest = line.split_off(split_at);
        lines.push(line.trim_end().to_owned());
        line = rest;
    }
    if !line.is_empty() || lines.is_empty() {
        lines.push(line);
    }

    lines
}

#[cfg(test)]
mod tests {
    use super::wrap_text;

    #[test]
    fn breaks_at_spaces_and_inside_a_word_that_is_too_long() {
        assert_eq!(wrap_text("Permission    read-only", 40), ["Permission    read-only"]);
        assert_eq!(wrap_text("one two three", 8), ["one two", "three"]);
        assert_eq!(wrap_text("abcdefgh", 3), ["abc", "def", "gh"]);
        assert_eq!(wrap_text("", 3), [""]);
    }

    #[test]
    fn never_breaks_inside_a_character() {
        assert_eq!(wrap_text("ääää", 1), ["ä", "ä", "ä", "ä"]);
        assert_eq!(wrap_text("日本", 1).concat(), "日本");
    }
}
