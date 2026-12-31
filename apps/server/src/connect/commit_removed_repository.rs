use std::path::Path;

use crate::multirepo::commit_in_home::commit_in_home;
use crate::multirepo::constants::{GIT_DIRECTORY, GITMODULES_FILE};
use crate::multirepo::run_git::run_git;
use crate::programs::program_error::ProgramError;
use crate::programs::program_runner::ProgramRunner;
use crate::workspace::constants::{HOME_CONFIG_FILE, REPOSITORIES_DIRECTORY};

/// Commits that a repository was taken out of a home, unless the owner has something of their own staged
/// there, which the commit would take along. Git is told to list every staged submodule, also the ones
/// whose changes the home never shows.
pub async fn commit_removed_repository(programs: &ProgramRunner, home: &Path, name: &str) -> Result<(), ProgramError> {
    if !home.join(GIT_DIRECTORY).is_dir() {
        return Ok(());
    }
    run_git(programs, &["add", "--", HOME_CONFIG_FILE], home).await?;
    let list_staged = ["diff", "--cached", "--name-only", "--ignore-submodules=none"];
    let staged = run_git(programs, &list_staged, home).await?;
    let repository = format!("{REPOSITORIES_DIRECTORY}/{name}");
    let is_the_offices = |path: &str| path == HOME_CONFIG_FILE || path == GITMODULES_FILE || path == repository;
    if !staged.lines().all(is_the_offices) {
        tracing::info!("something else is staged in the office's folder, so the disconnect isn't committed there");
        return Ok(());
    }

    commit_in_home(programs, home, &format!("chore: disconnect {name}")).await
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use tempfile::TempDir;

    use super::commit_removed_repository;
    use crate::programs::constants::GIT;
    use crate::programs::program_runner::ProgramRunner;
    use crate::programs::run_program::run_program;

    const SHOP: &str = "[submodule \"shop\"]\n\tpath = repos/shop\n\turl = https://github.com/example-org/shop.git\n";

    const BLOG: &str =
        "[submodule \"blog\"]\n\tpath = repos/blog\n\turl = https://github.com/example-org/blog.git\n\tignore = all\n";

    const FIRST_COMMIT: &str = "1111111111111111111111111111111111111111";

    const NEWER_COMMIT: &str = "2222222222222222222222222222222222222222";

    fn programs() -> ProgramRunner {
        ProgramRunner::new(|program, args, directory| Box::pin(run_program(program, args, directory)))
    }

    async fn git(directory: &Path, arguments: &[&str]) -> String {
        let author = ["-c", "user.name=Owner", "-c", "user.email=owner@example.com"];
        let arguments = ["-c", "commit.gpgsign=false"]
            .iter()
            .chain(&author)
            .chain(arguments)
            .map(|&argument| argument.to_owned())
            .collect();
        run_program(GIT, arguments, directory.to_path_buf()).await.unwrap()
    }

    /// A home whose `shop` was just taken out, as `remove_repository` leaves it: the submodule's removal is
    /// staged and `office.yml` is changed.
    async fn home_without_its_shop() -> TempDir {
        let home = tempfile::tempdir().unwrap();
        let root = home.path();
        git(root, &["init", "--quiet", "-b", "main"]).await;
        fs::write(root.join("office.yml"), "repos:\n  shop: {}\n  blog: {}\n").unwrap();
        fs::write(root.join(".gitmodules"), format!("{SHOP}{BLOG}")).unwrap();
        git(root, &["add", "--all"]).await;
        for name in ["shop", "blog"] {
            let entry = format!("160000,{FIRST_COMMIT},repos/{name}");
            git(root, &["update-index", "--add", "--cacheinfo", &entry]).await;
        }
        git(root, &["commit", "--quiet", "-m", "chore: start the office"]).await;

        fs::write(root.join("office.yml"), "repos:\n  blog: {}\n").unwrap();
        git(root, &["rm", "--cached", "--quiet", "--", "repos/shop"]).await;
        fs::write(root.join(".gitmodules"), BLOG).unwrap();
        git(root, &["add", "--", ".gitmodules"]).await;

        home
    }

    async fn last_commit(home: &Path) -> String {
        git(home, &["log", "-1", "--format=%s", "--name-only"]).await
    }

    #[tokio::test]
    async fn commits_that_the_repository_is_out_when_nothing_else_is_staged() {
        let home = home_without_its_shop().await;
        fs::write(home.path().join("notes.txt"), "not staged").unwrap();

        commit_removed_repository(&programs(), home.path(), "shop")
            .await
            .unwrap();

        assert_eq!(
            last_commit(home.path()).await,
            "chore: disconnect shop\n\n.gitmodules\noffice.yml\nrepos/shop"
        );
        assert_eq!(git(home.path(), &["status", "--porcelain"]).await, "?? notes.txt");
    }

    #[tokio::test]
    async fn leaves_the_commit_to_the_owner_when_a_file_of_theirs_is_staged() {
        let home = home_without_its_shop().await;
        fs::write(home.path().join("notes.txt"), "staged by the owner").unwrap();
        git(home.path(), &["add", "--", "notes.txt"]).await;

        commit_removed_repository(&programs(), home.path(), "shop")
            .await
            .unwrap();

        assert!(last_commit(home.path()).await.starts_with("chore: start the office"));
        assert_eq!(
            git(home.path(), &["diff", "--cached", "--name-only"]).await,
            ".gitmodules\nnotes.txt\noffice.yml\nrepos/shop"
        );
    }

    #[tokio::test]
    async fn leaves_the_commit_to_the_owner_when_another_repository_is_staged() {
        let home = home_without_its_shop().await;
        let entry = format!("160000,{NEWER_COMMIT},repos/blog");
        git(home.path(), &["update-index", "--cacheinfo", &entry]).await;

        commit_removed_repository(&programs(), home.path(), "shop")
            .await
            .unwrap();

        assert!(last_commit(home.path()).await.starts_with("chore: start the office"));
    }

    #[tokio::test]
    async fn commits_nothing_in_a_home_that_git_does_not_track() {
        let home = tempfile::tempdir().unwrap();
        fs::write(home.path().join("office.yml"), "office: {}\n").unwrap();

        commit_removed_repository(&programs(), home.path(), "shop")
            .await
            .unwrap();

        assert!(!home.path().join(".git").exists());
    }
}
