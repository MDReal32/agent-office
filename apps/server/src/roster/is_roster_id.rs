/// Whether `id` can name a room, a department or an agent edited from the page: lowercase words and
/// digits joined by single hyphens, so each is also a safe file name and YAML key, as
/// `^[a-z0-9]+(?:-[a-z0-9]+)*$` matches them.
pub fn is_roster_id(id: &str) -> bool {
    id.split('-').all(|word| {
        !word.is_empty()
            && word
                .chars()
                .all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit())
    })
}

#[cfg(test)]
mod tests {
    use super::is_roster_id;

    #[test]
    fn accepts_lowercase_words_joined_by_single_hyphens_only() {
        assert!(is_roster_id("frontend-programmer"));
        assert!(is_roster_id("qa2"));
        assert!(!is_roster_id("Not An Id"));
        assert!(!is_roster_id("-lead"));
        assert!(!is_roster_id("double--hyphen"));
        assert!(!is_roster_id(""));
    }
}
