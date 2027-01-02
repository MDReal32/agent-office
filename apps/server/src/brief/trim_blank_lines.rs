/// A Markdown text without the blank lines around it. The first line keeps its indent, which makes it
/// code.
pub fn trim_blank_lines(text: &str) -> &str {
    let text = text.trim_end();
    let indent_start = text.len() - text.trim_start().len();
    let line_start = text[..indent_start].rfind('\n').map_or(0, |newline| newline + 1);

    &text[line_start..]
}

#[cfg(test)]
mod tests {
    use super::trim_blank_lines;

    #[test]
    fn keeps_the_first_lines_indent() {
        assert_eq!(trim_blank_lines("\n  \n    code\n\ntext \n"), "    code\n\ntext");
        assert_eq!(trim_blank_lines("text"), "text");
        assert_eq!(trim_blank_lines(" \n "), "");
    }
}
