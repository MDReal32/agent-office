use std::path::{Path, PathBuf};

use super::constants::MODULES_DIRECTORY;
use super::disconnect_error::DisconnectError;
use crate::multirepo::constants::GIT_DIRECTORY;
use crate::multirepo::is_there::is_there;
use crate::workspace::constants::REPOSITORIES_DIRECTORY;

/// The git folder that a home keeps for one of its repositories and that has to leave with it. `None` when
/// the repository's folder holds its own. Anything else wouldn't work after the move, so it is refused.
pub fn find_module_folder(home: &Path, name: &str) -> Result<Option<PathBuf>, DisconnectError> {
    let is_folder = |path: &Path| path.symlink_metadata().is_ok_and(|found| found.is_dir());
    let folder = home.join(REPOSITORIES_DIRECTORY).join(name);
    if !is_folder(&folder) {
        return Err(DisconnectError::Unmovable("it has no folder of its own in repos"));
    }
    let git = folder.join(GIT_DIRECTORY);
    if is_folder(&git) {
        return Ok(None);
    }
    if !is_there(&git) {
        return Err(DisconnectError::Unmovable("its folder is no git repository"));
    }

    let module = home.join(GIT_DIRECTORY).join(MODULES_DIRECTORY).join(name);
    let link = if git.is_symlink() {
        String::new()
    } else {
        std::fs::read_to_string(&git)?
    };
    let target = link
        .strip_prefix("gitdir:")
        .and_then(|path| folder.join(path.trim()).canonicalize().ok());
    if !is_folder(&module) || target.is_none() || target != module.canonicalize().ok() {
        return Err(DisconnectError::Unmovable(
            "git keeps its history outside its folder, in a place the office doesn't know",
        ));
    }
    if is_there(&module.join(MODULES_DIRECTORY)) {
        return Err(DisconnectError::Unmovable(
            "it has submodules of its own, and git keeps theirs in the office's folder",
        ));
    }

    Ok(Some(module))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use tempfile::TempDir;

    use super::find_module_folder;
    use crate::connect::disconnect_error::DisconnectError;

    fn home_with(folders: &[&str], link: Option<&str>) -> TempDir {
        let home = tempfile::tempdir().unwrap();
        for folder in folders {
            fs::create_dir_all(home.path().join(folder)).unwrap();
        }
        if let Some(link) = link {
            fs::write(home.path().join("repos/shop/.git"), link).unwrap();
        }

        home
    }

    fn refusal(home: &Path) -> String {
        match find_module_folder(home, "shop") {
            Err(DisconnectError::Unmovable(why)) => why.to_owned(),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn finds_nothing_to_move_along_when_the_folder_holds_its_own_git_folder() {
        let home = home_with(&["repos/shop/.git", ".git/modules/shop"], None);

        assert_eq!(find_module_folder(home.path(), "shop").unwrap(), None);
    }

    #[test]
    fn finds_the_git_folder_that_the_home_keeps_for_a_submodule() {
        let home = home_with(
            &["repos/shop", ".git/modules/shop"],
            Some("gitdir: ../../.git/modules/shop\n"),
        );

        assert_eq!(
            find_module_folder(home.path(), "shop").unwrap(),
            Some(home.path().join(".git/modules/shop"))
        );
    }

    #[test]
    fn refuses_a_repository_without_a_folder_or_without_git() {
        let home = home_with(&["repos", "elsewhere"], None);
        assert!(refusal(home.path()).contains("no folder"));

        std::os::unix::fs::symlink(home.path().join("elsewhere"), home.path().join("repos/shop")).unwrap();
        assert!(refusal(home.path()).contains("no folder"));

        let home = home_with(&["repos/shop", ".git/modules/shop"], None);
        assert!(refusal(home.path()).contains("no git repository"));
    }

    #[test]
    fn refuses_a_git_folder_that_is_not_the_homes_own_for_it() {
        let worktree = "gitdir: ../../.git/modules/blog/worktrees/shop\n";
        for link in [worktree, "gitdir: ../../.git/modules/gone\n", "not a link\n"] {
            let home = home_with(
                &["repos/shop", ".git/modules/shop", ".git/modules/blog/worktrees/shop"],
                Some(link),
            );

            assert!(refusal(home.path()).contains("outside its folder"), "{link}");
        }
    }

    #[test]
    fn refuses_a_submodule_with_submodules_of_its_own() {
        let home = home_with(
            &["repos/shop", ".git/modules/shop/modules/parts"],
            Some("gitdir: ../../.git/modules/shop\n"),
        );

        assert!(refusal(home.path()).contains("submodules of its own"));
    }
}
