use std::path::Path;

use super::constants::RULES_FOLDER;

/// The project's rules files that load with every request, since nothing at their top says which files
/// they are about.
pub fn list_unscoped_rules(root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    collect(root, RULES_FOLDER.trim_end_matches('/'), &mut found);
    found.sort();

    found
}

fn collect(root: &Path, folder: &str, found: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(root.join(folder)) else {
        return;
    };
    for entry in entries.flatten() {
        let (Ok(kind), Ok(name)) = (entry.file_type(), entry.file_name().into_string()) else {
            continue;
        };
        let path = format!("{folder}/{name}");
        if kind.is_dir() {
            collect(root, &path, found);
        } else if kind.is_file()
            && name.ends_with(".md")
            && std::fs::read_to_string(entry.path()).is_ok_and(|text| !text.starts_with("---"))
        {
            found.push(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::list_unscoped_rules;

    #[test]
    fn finds_them_in_every_folder() {
        let root = tempfile::tempdir().unwrap();
        let rules = root.path().join(".claude/rules");
        std::fs::create_dir_all(rules.join("code-style")).unwrap();
        for (file, text) in [
            ("git.md", "# Git\n"),
            ("nx.md", "---\npaths:\n  - \"nx.json\"\n---\n"),
            ("code-style/general.md", "# General\n"),
            ("notes.txt", "none"),
        ] {
            std::fs::write(rules.join(file), text).unwrap();
        }

        assert_eq!(
            list_unscoped_rules(root.path()),
            [".claude/rules/code-style/general.md", ".claude/rules/git.md"]
        );
        assert!(list_unscoped_rules(&rules).is_empty());
    }
}
