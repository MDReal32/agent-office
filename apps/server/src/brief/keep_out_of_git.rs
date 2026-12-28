use std::path::{Path, PathBuf};

const EXCLUDE_FILE: &str = "info/exclude";

const GIT_FILE_KEY: &str = "gitdir:";

/// Has git leave `path` out of the repository on this machine only, so nobody commits it by accident and
/// nothing in the repository says so. A folder that is no git checkout stays as it is.
pub fn keep_out_of_git(repository_root: &Path, path: &str) -> std::io::Result<()> {
    let Some(git_directory) = find_git_directory(repository_root)? else {
        return Ok(());
    };
    let file = git_directory.join(EXCLUDE_FILE);
    let mut text = if file.exists() {
        std::fs::read_to_string(&file)?
    } else {
        String::new()
    };
    let line = format!("/{path}");
    if text.lines().any(|known| known == line) {
        return Ok(());
    }
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&line);
    text.push('\n');
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }

    std::fs::write(file, text)
}

/// A submodule's `.git` is a file that names the folder.
fn find_git_directory(repository_root: &Path) -> std::io::Result<Option<PathBuf>> {
    let git = repository_root.join(".git");
    if git.is_dir() {
        return Ok(Some(git));
    }
    if !git.exists() {
        return Ok(None);
    }

    Ok(std::fs::read_to_string(&git)?
        .trim()
        .strip_prefix(GIT_FILE_KEY)
        .map(|directory| repository_root.join(directory.trim())))
}

#[cfg(test)]
mod tests {
    use super::keep_out_of_git;

    #[test]
    fn adds_the_path_once_also_in_a_submodule() {
        let home = tempfile::tempdir().unwrap();
        let shop = home.path().join("repos/shop");
        let git = home.path().join(".git/modules/shop");
        std::fs::create_dir_all(&shop).unwrap();
        std::fs::create_dir_all(git.join("info")).unwrap();
        std::fs::write(shop.join(".git"), "gitdir: ../../.git/modules/shop\n").unwrap();
        std::fs::write(git.join("info/exclude"), "*.log").unwrap();

        keep_out_of_git(&shop, "brief.md").unwrap();
        keep_out_of_git(&shop, "brief.md").unwrap();

        let text = std::fs::read_to_string(git.join("info/exclude")).unwrap();
        assert_eq!(text, "*.log\n/brief.md\n");
    }

    #[test]
    fn leaves_a_folder_without_git_alone() {
        let folder = tempfile::tempdir().unwrap();

        keep_out_of_git(folder.path(), "brief.md").unwrap();

        assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 0);
    }
}
