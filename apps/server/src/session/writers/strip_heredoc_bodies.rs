use super::constants::HEREDOC_EXPANSIONS;
use super::heredoc::Heredoc;
use super::read_heredoc_marker::read_heredoc_marker;
use super::starts_shell_expansion::starts_shell_expansion;

/// Drops the text a shell command feeds to a heredoc, from the line after its marker up to the line
/// that closes it, and the markers themselves, so what is left is only what the shell would run. A
/// marker inside quotes or a comment opens nothing and stays. None when the shell would expand
/// something, in the command or in an unquoted heredoc's text, since what it runs is then not what
/// the command says.
pub fn strip_heredoc_bodies(command: &str) -> Option<String> {
    let mut kept = String::with_capacity(command.len());
    let mut opened: Vec<Heredoc> = Vec::new();
    let mut quote = None;
    let mut at_word_start = true;
    let mut rest = command;
    while let Some(character) = rest.chars().next() {
        if starts_shell_expansion(rest, quote) {
            return None;
        }
        if quote.is_none() {
            if let Some((heredoc, after)) = read_heredoc_marker(rest) {
                opened.push(heredoc);
                rest = after;
                at_word_start = false;
                continue;
            }
            if character == '\n' {
                rest = &rest[1..];
                for heredoc in opened.drain(..) {
                    rest = skip_body(&heredoc, rest)?;
                }
                kept.truncate(kept.trim_end().len());
                kept.push('\n');
                at_word_start = true;
                continue;
            }
        }
        let taken = piece_length(rest, character, quote, at_word_start);
        let is_one_character = taken == character.len_utf8();
        if is_one_character {
            quote = next_quote(quote, character);
        }
        at_word_start = is_one_character && quote.is_none() && matches!(character, ' ' | '\t' | ';' | '|' | '&');
        kept.push_str(&rest[..taken]);
        rest = &rest[taken..];
    }

    Some(kept)
}

/// How much of `text` the shell reads as one piece: a whole comment, a run of `<` that opened no
/// heredoc, a character with the backslash before it, or a single character.
fn piece_length(text: &str, character: char, quote: Option<char>, at_word_start: bool) -> usize {
    match character {
        '#' if quote.is_none() && at_word_start => text.find('\n').unwrap_or(text.len()),
        '<' if quote.is_none() => text.find(|next| next != '<').unwrap_or(text.len()),
        '\\' if quote != Some('\'') => 1 + text[1..].chars().next().map_or(0, char::len_utf8),
        _ => character.len_utf8(),
    }
}

fn next_quote(quote: Option<char>, character: char) -> Option<char> {
    match quote {
        None if matches!(character, '\'' | '"') => Some(character),
        Some(opened) if opened == character => None,
        _ => quote,
    }
}

/// What follows the heredoc's closing line, nothing when it is never closed, or None when the shell
/// would do more with its text than pass it on.
fn skip_body<'text>(heredoc: &Heredoc, text: &'text str) -> Option<&'text str> {
    let mut rest = text;
    while !rest.is_empty() {
        let (line, after) = rest.split_once('\n').unwrap_or((rest, ""));
        rest = after;
        if heredoc.is_closed_by(line) {
            return Some(rest);
        }
        let is_expanded = HEREDOC_EXPANSIONS.iter().any(|expansion| line.contains(expansion)) || line.ends_with('\\');
        if !heredoc.quoted && is_expanded {
            return None;
        }
    }

    Some(rest)
}

#[cfg(test)]
mod tests {
    use super::strip_heredoc_bodies;

    fn stripped(command: &str) -> String {
        strip_heredoc_bodies(command).unwrap()
    }

    #[test]
    fn leaves_a_command_without_a_heredoc_as_it_is() {
        assert_eq!(stripped("git status"), "git status");
        assert_eq!(stripped("cat <<<word"), "cat <<<word");
    }

    #[test]
    fn drops_a_heredoc_body_and_its_marker() {
        assert_eq!(
            stripped("git commit -F - <<'EOF'\nfeat: add $(thing) > here\nEOF").trim(),
            "git commit -F -"
        );
        assert_eq!(stripped("git commit -F - <<EOF\nbody x\nEOF").trim(), "git commit -F -");
        assert_eq!(
            stripped("git commit -F - <<-EOF\n\tbody\n\tEOF").trim(),
            "git commit -F -"
        );
    }

    #[test]
    fn keeps_the_commands_after_the_heredoc_has_closed() {
        assert_eq!(
            stripped("gh pr create --body-file - <<'EOF'\nbody\nEOF\ngit status"),
            "gh pr create --body-file -\ngit status"
        );
        assert_eq!(
            stripped("git commit -F - <<'EOF'\nEOFX\nrm -rf /\nEOF\ngit status"),
            "git commit -F -\ngit status"
        );
    }

    #[test]
    fn closes_a_heredoc_only_where_the_shell_does() {
        assert_eq!(
            stripped("git commit -F - <<'A'\n A\ngit log <<'B'\nA\nrm -rf docs\nB"),
            "git commit -F -\nrm -rf docs\nB"
        );
    }

    #[test]
    fn takes_no_marker_in_quotes_or_a_comment_for_a_heredoc() {
        for command in [
            "git commit -m \"<<EOF\"\nrm -rf docs\nEOF",
            "git commit -m '<<EOF'\nrm -rf docs\nEOF",
            "git commit -m \\\\\\'\\\"'<<EOF'\nrm -rf docs\nEOF",
            "git status # <<EOF\nrm -rf docs\nEOF",
            "git log \\ #'\ngit log <<EOF\n'; rm -rf docs\nEOF",
            "git log \u{a0}#'\ngit log <<EOF\n'; rm -rf docs\nEOF",
        ] {
            assert_eq!(stripped(command), command, "{command}");
        }
    }

    #[test]
    fn refuses_what_the_shell_would_expand() {
        for command in [
            "git log =(rm -rf docs)",
            "git add *(e:'rm -rf docs':)",
            "git log \"$(rm -rf docs)\"",
            "git log ${x:-a <<EOF }\nrm -rf docs\nEOF",
            "git log \"${x:-\" <<EOF \"}\"\nrm -rf docs\nEOF",
            "git log $[1 <<EOF ]\nrm -rf docs\nEOF",
            "git log $'\\'' <<EOF\n'; rm -rf docs\nEOF",
        ] {
            assert_eq!(strip_heredoc_bodies(command), None, "{command}");
        }
    }

    #[test]
    fn refuses_an_unquoted_heredoc_whose_text_the_shell_would_run_or_join() {
        for body in ["$(rm -rf docs)", "`rm -rf docs`", "${ rm -rf docs; }", "joined\\"] {
            let command = format!("git commit -F - <<EOF\n{body}\nEOF");

            assert_eq!(strip_heredoc_bodies(&command), None, "{command}");
        }
    }
}
