use super::constants::RULES_FOLDER;

/// Whether an agent's answer names a file that can only be a rule, and nothing outside the folder.
pub fn is_rule_file(path: &str) -> bool {
    let Some(name) = path
        .strip_prefix(RULES_FOLDER)
        .and_then(|name| name.strip_suffix(".md"))
    else {
        return false;
    };

    name.split('/').all(|part| {
        !part.is_empty()
            && !part.starts_with('.')
            && part
                .chars()
                .all(|letter| letter.is_alphanumeric() || matches!(letter, '-' | '_' | '.'))
    })
}

#[cfg(test)]
mod tests {
    use super::is_rule_file;

    #[test]
    fn takes_only_a_rule_in_its_folder() {
        assert!(is_rule_file(".claude/rules/git.md"));
        assert!(is_rule_file(".claude/rules/code-style/data-base.md"));
        for path in [
            ".claude/rules/../settings.md",
            ".claude/rules/.md",
            ".claude/rules/a//b.md",
            ".claude/settings.json",
            "/etc/rules/git.md",
            ".claude/rules/git.sh",
        ] {
            assert!(!is_rule_file(path), "{path}");
        }
    }
}
