use super::is_plain_path::is_plain_path;

/// The tokens a text writes between backticks on one line that hold a `/` and are plain paths.
pub fn find_backticked_paths(text: &str) -> Vec<&str> {
    text.lines()
        .flat_map(|line| line.split('`').skip(1).step_by(2))
        .filter(|token| token.contains('/') && is_plain_path(token))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::find_backticked_paths;

    #[test]
    fn finds_the_paths_in_backticks_and_leaves_the_rest() {
        let text = "Start in `apps/server/src/main.rs`, not in apps/server/src/lib.rs.\nRun `yarn nx run server:test` and read `docs/code/`, `Cargo.toml` and `https://example.org/a`.\n```\nls `pwd`/docs\n```";

        assert_eq!(find_backticked_paths(text), ["apps/server/src/main.rs", "docs/code/"]);
    }

    #[test]
    fn finds_none_in_a_text_without_backticks() {
        assert!(find_backticked_paths("apps/server/src/main.rs").is_empty());
        assert!(find_backticked_paths("").is_empty());
    }
}
