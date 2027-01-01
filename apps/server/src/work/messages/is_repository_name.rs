const NO_NAMES: [&str; 8] = ["it", "this", "that", "them", "all", "everything", "me", "us"];

/// Whether a lowercase word of a message can name a repository: its name, its owner/name or its address,
/// and not a word that only stands for one, such as “it”.
pub fn is_repository_name(word: &str) -> bool {
    let is_written_as_one = word
        .chars()
        .all(|letter| letter.is_ascii_alphanumeric() || "-_./:@".contains(letter));

    !word.is_empty() && is_written_as_one && !NO_NAMES.contains(&word)
}

#[cfg(test)]
mod tests {
    use super::is_repository_name;

    #[test]
    fn takes_a_name_an_owner_with_a_name_and_an_address() {
        for word in ["shop", "example-org/shop", "https://github.com/example-org/shop.git"] {
            assert!(is_repository_name(word), "{word}");
        }
    }

    #[test]
    fn takes_no_word_that_only_stands_for_a_repository_and_no_empty_one() {
        for word in ["it", "everything", "магазин", "shop,blog", ""] {
            assert!(!is_repository_name(word), "{word}");
        }
    }
}
