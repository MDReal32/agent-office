use std::path::Path;

/// The folder Claude Code keeps a workspace's sessions in: its path with every character but ASCII
/// letters and digits made a hyphen.
pub fn claude_project_folder_name(workspace_root: &Path) -> String {
    workspace_root
        .to_string_lossy()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '-'
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::claude_project_folder_name;

    #[test]
    fn makes_every_character_but_ascii_letters_and_digits_a_hyphen() {
        assert_eq!(
            claude_project_folder_name(Path::new("/Users/me/Projects/my_app.v2")),
            "-Users-me-Projects-my-app-v2"
        );
    }
}
