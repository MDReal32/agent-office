/// Whether HR may name a branch this, as `BRANCH_NAME_PATTERN` matches it: lowercase, and never
/// starting like one of git's options.
pub fn is_branch_name(name: &str) -> bool {
    let is_word = |letter: char| letter.is_ascii_lowercase() || letter.is_ascii_digit();

    name.starts_with(is_word) && name.chars().all(|letter| is_word(letter) || "._/-".contains(letter))
}

#[cfg(test)]
mod tests {
    use super::is_branch_name;

    #[test]
    fn accepts_a_lowercase_branch_name_and_refuses_an_option_or_a_space() {
        assert!(is_branch_name("feat/agents/researcher-2"));
        for name in ["", "--force", "/feat", "feat/New", "feat/a b", "feat/a;b"] {
            assert!(!is_branch_name(name), "{name}");
        }
    }
}
