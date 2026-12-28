/// Whether `value` can be the login of a GitHub user or organization: letters, digits and single hyphens between
/// them, as GitHub allows them, and the underscore before a company's short name.
pub fn is_github_login(value: &str) -> bool {
    value.split('-').all(|part| {
        !part.is_empty()
            && part
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || character == '_')
    })
}

#[cfg(test)]
mod tests {
    use super::is_github_login;

    #[test]
    fn takes_a_login_and_nothing_else() {
        for value in ["example-org", "a", "A1-b2-C3", "octo-cat_example"] {
            assert!(is_github_login(value), "{value}");
        }
        for value in ["", "-org", "org-", "a--b", "github.com/org", "my org", "орг"] {
            assert!(!is_github_login(value), "{value}");
        }
    }
}
