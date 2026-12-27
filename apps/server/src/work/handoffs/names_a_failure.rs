use super::constants::NO_FAILURE_WORDS;

/// Whether a handoff's words about failed attempts name one.
pub fn names_a_failure(failed_attempts: &str) -> bool {
    let words = failed_attempts.trim().trim_end_matches('.').to_lowercase();

    !NO_FAILURE_WORDS.contains(&words.as_str())
}

#[cfg(test)]
mod tests {
    use super::names_a_failure;

    #[test]
    fn tells_a_failure_from_the_words_for_none() {
        for none in ["", "None.", "nothing", " Not known. "] {
            assert!(!names_a_failure(none), "{none}");
        }
        assert!(names_a_failure("Caching the list: it went stale."));
    }
}
