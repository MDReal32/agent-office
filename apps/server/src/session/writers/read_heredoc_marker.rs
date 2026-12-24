use super::heredoc::Heredoc;

/// The heredoc `text` opens with, and what follows its marker. A delimiter that is anything but one
/// plain word, quoted whole or not at all, is not read, since the shell may close it elsewhere.
pub fn read_heredoc_marker(text: &str) -> Option<(Heredoc, &str)> {
    let marker = text.strip_prefix("<<")?;
    let (strips_tabs, marker) = match marker.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, marker),
    };
    let marker = marker.trim_start_matches([' ', '\t']);
    let quote = marker
        .chars()
        .next()
        .filter(|character| matches!(character, '\'' | '"'));
    let word = quote.and_then(|quote| marker.strip_prefix(quote)).unwrap_or(marker);
    let end = word
        .find(|character: char| !character.is_ascii_alphanumeric() && character != '_')
        .unwrap_or(word.len());
    let (delimiter, rest) = word.split_at(end);
    let rest = match quote {
        Some(quote) => rest.strip_prefix(quote)?,
        None => rest,
    };
    let is_whole_word = rest.is_empty() || rest.starts_with([' ', '\t', '\n', ';', '|', '&']);
    if delimiter.is_empty() || delimiter.starts_with(|first: char| first.is_ascii_digit()) || !is_whole_word {
        return None;
    }

    Some((
        Heredoc {
            delimiter: delimiter.to_owned(),
            quoted: quote.is_some(),
            strips_tabs,
        },
        rest,
    ))
}

#[cfg(test)]
mod tests {
    use super::read_heredoc_marker;
    use crate::session::writers::heredoc::Heredoc;

    #[test]
    fn reads_a_plain_a_quoted_and_a_dashed_marker() {
        let heredoc = |quoted, strips_tabs| Heredoc {
            delimiter: "EOF".to_owned(),
            quoted,
            strips_tabs,
        };

        assert_eq!(read_heredoc_marker("<<EOF"), Some((heredoc(false, false), "")));
        assert_eq!(read_heredoc_marker("<< 'EOF' -q"), Some((heredoc(true, false), " -q")));
        assert_eq!(
            read_heredoc_marker("<<-\"EOF\"; git status"),
            Some((heredoc(true, true), "; git status"))
        );
    }

    #[test]
    fn reads_no_marker_whose_delimiter_the_shell_may_take_otherwise() {
        for text in [
            "<<<word",
            "<<EOF.txt",
            "<<EOF\r\n",
            "<<'EOF'x",
            "<<''EOF' ",
            "<<'EOF",
            "<<\\EOF",
            "<<E'O'F",
            "<<1",
            "<<",
            "<file",
        ] {
            assert_eq!(read_heredoc_marker(text), None, "{text}");
        }
    }
}
