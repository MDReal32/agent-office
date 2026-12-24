/// Whether `value` can be a GitHub organization's login: letters, digits and single hyphens between
/// them, as GitHub allows them.
pub fn is_github_org(value: &str) -> bool {
    value
        .split('-')
        .all(|part| !part.is_empty() && part.chars().all(|character| character.is_ascii_alphanumeric()))
}

#[cfg(test)]
mod tests {
    use super::is_github_org;

    #[test]
    fn takes_a_login_and_nothing_else() {
        for value in ["example-org", "a", "A1-b2-C3"] {
            assert!(is_github_org(value), "{value}");
        }
        for value in ["", "-org", "org-", "a--b", "github.com/org", "my org", "орг"] {
            assert!(!is_github_org(value), "{value}");
        }
    }
}
