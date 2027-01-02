use std::path::Path;

/// The text with its links to the project's files still leading there from `file`, which lies deeper
/// than where they were written.
pub fn move_links(text: &str, file: &str, root: &Path) -> String {
    let up = "../".repeat(file.matches('/').count());
    let mut parts = text.split("](");
    let mut moved = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        moved.push_str("](");
        let target = part.split([')', '#', ' ', '\n']).next().unwrap_or_default();
        if !target.is_empty() && !target.starts_with('/') && root.join(target).exists() {
            moved.push_str(&up);
        }
        moved.push_str(part);
    }

    moved
}

#[cfg(test)]
mod tests {
    use super::move_links;

    #[test]
    fn leads_to_the_same_file_and_leaves_other_links() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("GUIDE.md"), "").unwrap();
        let text = "See [the guide](GUIDE.md#start), [the site](https://example.com) and `list[0](1)`.";

        assert_eq!(
            move_links(text, ".claude/rules/code-style/a.md", root.path()),
            "See [the guide](../../../GUIDE.md#start), [the site](https://example.com) and `list[0](1)`."
        );
    }
}
