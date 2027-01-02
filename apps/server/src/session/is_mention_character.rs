/// Whether a letter may be part of an agent's id in an `@` mention, as `[\w.:-]` matches it.
pub fn is_mention_character(letter: char) -> bool {
    letter.is_ascii_alphanumeric() || matches!(letter, '_' | '.' | ':' | '-')
}
