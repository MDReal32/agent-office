use std::path::Path;

/// What the owner is told once a repository is out of the office, with where its folder is `kept`.
pub fn describe_disconnected(name: &str, kept: &Path) -> String {
    format!(
        "{name} is out of the office. Its folder is kept in {}. It is a complete git repository, with any unsaved changes and its .env files still in it. The office never deletes it, so delete it yourself when you no longer need it.",
        kept.display()
    )
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::describe_disconnected;

    #[test]
    fn says_where_the_folder_is_kept_and_that_the_owner_deletes_it() {
        let told = describe_disconnected("shop", Path::new("/office/.state/disconnected/shop-2"));

        assert_eq!(
            told,
            "shop is out of the office. Its folder is kept in /office/.state/disconnected/shop-2. It is a complete git repository, with any unsaved changes and its .env files still in it. The office never deletes it, so delete it yourself when you no longer need it."
        );
    }
}
