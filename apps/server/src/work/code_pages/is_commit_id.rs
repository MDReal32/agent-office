/// Whether the text is written like a commit's id or its start: 4 to 64 hexadecimal digits. Anything else
/// is never handed to git, so a page can't slip an option into its command.
pub fn is_commit_id(text: &str) -> bool {
    (4..=64).contains(&text.len()) && text.chars().all(|digit| digit.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::is_commit_id;

    #[test]
    fn takes_whole_and_short_commit_ids() {
        for text in ["1a2b", "1A2B3C4", "9fceb02d0ae598e95dc970b74767f19372d61af8"] {
            assert!(is_commit_id(text), "{text}");
        }
    }

    #[test]
    fn refuses_what_is_not_a_commit_id() {
        for text in ["", "1a2", "HEAD", "main", "--output=x", "1a2b 3c4d"] {
            assert!(!is_commit_id(text), "{text}");
        }
        assert!(!is_commit_id(&"a".repeat(65)));
    }
}
