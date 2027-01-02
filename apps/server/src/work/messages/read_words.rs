use super::constants::FILLER_WORDS;

/// The words of a short message that say something, in lowercase and without the signs around them.
pub fn read_words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .replace('\u{307}', "")
        .replace('’', "'")
        .split_whitespace()
        .map(|word| word.trim_matches(|letter: char| !letter.is_alphanumeric() && letter != '#'))
        .filter(|word| !word.is_empty() && !FILLER_WORDS.contains(word))
        .map(str::to_owned)
        .collect()
}
