/// Whether the token is written like the path of a file or folder: not empty, and only letters, digits and
/// `-`, `_`, `.`, `/`, `@` and `+`. An address, a pattern or a placeholder such as `repos/<name>` isn't one.
pub fn is_plain_path(token: &str) -> bool {
    !token.is_empty()
        && token
            .chars()
            .all(|letter| letter.is_alphanumeric() || "-_./@+".contains(letter))
}

#[cfg(test)]
mod tests {
    use super::is_plain_path;

    #[test]
    fn takes_the_paths_of_files_and_folders() {
        for token in [
            "Cargo.toml",
            "apps/server/src/work/flow/take_step.rs",
            "docs/code/",
            "./docs",
            "node_modules/@types/node",
            "routes/+page.svelte",
        ] {
            assert!(is_plain_path(token), "{token}");
        }
    }

    #[test]
    fn refuses_addresses_patterns_placeholders_and_sentences() {
        for token in [
            "",
            "https://example.org/shop",
            "apps/*/src",
            "repos/<name>",
            "{{country}}/list",
            "~/.agent-office",
            "take_step.rs:102",
            "docs/code and more",
        ] {
            assert!(!is_plain_path(token), "{token}");
        }
    }
}
