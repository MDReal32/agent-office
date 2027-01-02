const FILLER_WORDS: [&str; 9] = [
    "please",
    "pls",
    "the",
    "my",
    "our",
    "repo",
    "repository",
    "репозиторий",
    "пожалуйста",
];

/// The words of a message about a repository, in lowercase, without the signs around them and without
/// the words that change nothing.
pub fn read_repository_words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split_whitespace()
        .map(|word| word.trim_matches(|letter: char| "“”\"'`.,!?".contains(letter)))
        .filter(|word| !word.is_empty() && !FILLER_WORDS.contains(word))
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::read_repository_words;

    #[test]
    fn keeps_the_words_that_say_something() {
        assert_eq!(
            read_repository_words("Please, connect the “Shop” repo!"),
            ["connect", "shop"]
        );
        assert_eq!(
            read_repository_words("connect https://github.com/example-org/shop.git."),
            ["connect", "https://github.com/example-org/shop.git"]
        );
        assert_eq!(read_repository_words(" ?! "), Vec::<String>::new());
    }
}
