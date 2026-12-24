/// Whether the shell would run or compute something where `text` starts, read inside `quote`: a
/// substitution or an expansion, `$'` whose escapes move the end of the quote, and outside quotes a
/// parenthesis, which opens a subshell and in zsh also runs a command from inside a word, as `=(…)`.
pub fn starts_shell_expansion(text: &str, quote: Option<char>) -> bool {
    if quote == Some('\'') {
        return false;
    }
    let mut characters = text.chars();
    match (characters.next(), characters.next()) {
        (Some('`'), _) | (Some('$'), Some('(' | '{' | '[')) => true,
        (Some('('), _) | (Some('$'), Some('\'')) => quote.is_none(),
        _ => false,
    }
}
