/// The words as a sentence lists them: `Dari and Pashto`, `German, French and Italian`.
pub fn join_words(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [only] => only.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::join_words;

    #[test]
    fn joins_as_a_sentence_does() {
        let words = ["German", "French", "Italian"].map(str::to_owned);

        assert_eq!(join_words(&words[..1]), "German");
        assert_eq!(join_words(&words[..2]), "German and French");
        assert_eq!(join_words(&words), "German, French and Italian");
    }
}
