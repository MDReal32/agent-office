use std::path::Path;

use super::disconnect_error::DisconnectError;
use crate::multirepo::constants::GIT_DIRECTORY;
use crate::multirepo::migration_journal::MigrationJournal;
use crate::multirepo::run_git::run_git;
use crate::programs::program_runner::ProgramRunner;

const WORK_FOLDER: &str = "core.worktree";

/// Gives a repository that left a home the git folder the home kept for it, in place of the file that
/// pointed there, so that it is a whole repository on its own. Git runs in the home: in the kept folder it
/// would still look for the repository where it was.
pub async fn move_git_folder(
    programs: &ProgramRunner,
    home: &Path,
    module: &Path,
    kept: &Path,
    journal: &mut MigrationJournal,
) -> Result<(), DisconnectError> {
    let git = kept.join(GIT_DIRECTORY);
    journal.set_aside(&git)?;
    journal.move_entry(module, &git)?;

    let config = git.join("config");
    journal.back_up(&config)?;
    let config = config.to_string_lossy();
    let keys = run_git(programs, &["config", "--file", &config, "--name-only", "--list"], home).await?;
    if keys.lines().any(|key| key == WORK_FOLDER) {
        let forget = ["config", "--file", &config, "--unset-all", WORK_FOLDER];
        run_git(programs, &forget, home).await?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::move_git_folder;
    use crate::multirepo::migration_journal::MigrationJournal;
    use crate::programs::program_runner::ProgramRunner;
    use crate::programs::run_program::run_program;

    const OLD_PLACE: &str = "\tworktree = ../../../repos/shop\n";

    const BARE: &str = "\tbare = false\n";

    const CASE: &str = "\tignorecase = true\n";

    const USER: &str = "[user]\n\tname = Example Owner\n";

    const REMOTE: &str = "[remote \"origin\"]\n\turl = https://github.com/example-org/shop.git\n";

    /// The settings of `[core]` with the old place as the first, the middle and the last of them.
    const POSITIONS: [[&str; 3]; 3] = [
        [OLD_PLACE, BARE, CASE],
        [BARE, OLD_PLACE, CASE],
        [BARE, CASE, OLD_PLACE],
    ];

    /// What the kept folder's git settings say after the git folder that a home held for it, with
    /// `settings` in it, moved in.
    async fn settings_after_the_move(settings: &str) -> String {
        let folder = tempfile::tempdir().unwrap();
        let home = folder.path().join("home");
        let module = home.join(".git/modules/shop");
        let kept = home.join(".state/disconnected/shop");
        fs::create_dir_all(&module).unwrap();
        fs::create_dir_all(&kept).unwrap();
        fs::write(module.join("config"), settings).unwrap();
        fs::write(kept.join(".git"), "gitdir: ../../../.git/modules/shop\n").unwrap();
        let programs = ProgramRunner::new(|program, args, directory| Box::pin(run_program(program, args, directory)));
        let mut journal = MigrationJournal::begin(&home).unwrap();

        move_git_folder(&programs, &home, &module, &kept, &mut journal)
            .await
            .unwrap();
        journal.commit().unwrap();

        assert!(!module.exists());
        fs::read_to_string(kept.join(".git/config")).unwrap()
    }

    #[tokio::test]
    async fn forgets_the_old_place_wherever_it_stands_among_the_settings() {
        let without = format!("[core]\n{BARE}{CASE}");
        for settings in POSITIONS {
            let core = format!("[core]\n{}", settings.concat());

            assert_eq!(settings_after_the_move(&core).await, without, "{core}");
            assert_eq!(
                settings_after_the_move(&format!("{core}{REMOTE}")).await,
                format!("{without}{REMOTE}"),
                "{core}"
            );
            assert_eq!(
                settings_after_the_move(&format!("{USER}{core}{REMOTE}")).await,
                format!("{USER}{without}{REMOTE}"),
                "{core}"
            );
        }
    }

    #[tokio::test]
    async fn forgets_the_old_place_that_is_the_only_setting_of_its_section() {
        let core = format!("[core]\n{OLD_PLACE}");

        assert_eq!(settings_after_the_move(&core).await, "");
        assert_eq!(settings_after_the_move(&format!("{core}{REMOTE}")).await, REMOTE);
        assert_eq!(settings_after_the_move(&format!("{USER}{core}")).await, USER);
        assert_eq!(
            settings_after_the_move(&format!("{USER}{core}{REMOTE}")).await,
            format!("{USER}{REMOTE}")
        );
    }

    #[tokio::test]
    async fn forgets_the_old_place_of_a_file_without_a_final_newline() {
        let without = format!("[core]\n{BARE}{CASE}");
        let [first, middle, last] = POSITIONS.map(|settings| format!("[core]\n{}", settings.concat()));

        assert_eq!(settings_after_the_move(first.trim_end()).await, without.trim_end());
        assert_eq!(settings_after_the_move(middle.trim_end()).await, without.trim_end());
        assert_eq!(settings_after_the_move(last.trim_end()).await, without);
    }

    #[tokio::test]
    async fn forgets_the_old_place_of_a_file_with_windows_line_endings() {
        let windows = |text: &str| text.replace('\n', "\r\n");
        let without = windows(&format!("[core]\n{BARE}{CASE}{REMOTE}"));
        for settings in POSITIONS {
            let core = format!("[core]\n{}{REMOTE}", settings.concat());

            assert_eq!(settings_after_the_move(&windows(&core)).await, without, "{core}");
        }
    }

    #[tokio::test]
    async fn forgets_the_old_place_however_often_and_in_whatever_letters_it_is_written() {
        let twice = format!("[core]\n{OLD_PLACE}{BARE}{OLD_PLACE}{REMOTE}");
        let in_capitals = format!("[Core]\n{BARE}\tWorkTree = ../../../repos/shop\n{REMOTE}");

        assert_eq!(settings_after_the_move(&twice).await, format!("[core]\n{BARE}{REMOTE}"));
        assert_eq!(
            settings_after_the_move(&in_capitals).await,
            format!("[Core]\n{BARE}{REMOTE}")
        );
    }

    #[tokio::test]
    async fn leaves_the_comments_around_the_old_place() {
        let above = "# The team's own\n";
        let core = format!("[core]\n{BARE}{above}{OLD_PLACE}; Ask before you change it\n{CASE}");

        assert_eq!(
            settings_after_the_move(&core).await,
            format!("[core]\n{BARE}{above}; Ask before you change it\n{CASE}")
        );
    }

    #[tokio::test]
    async fn leaves_settings_that_name_no_old_place_as_they_were() {
        let other_names = format!(
            "[core]\n{BARE}\tworktrees = ../../../repos/shop\n[extensions]\n\tworktreeConfig = true\n\
             [branch \"worktree\"]\n\tremote = origin\n{REMOTE}"
        );
        for settings in [
            String::new(),
            format!("{USER}[core]\n{BARE}{CASE}{REMOTE}"),
            other_names,
        ] {
            assert_eq!(settings_after_the_move(&settings).await, settings);
        }
    }
}
