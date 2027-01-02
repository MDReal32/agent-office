use std::path::{Path, PathBuf};

use super::disconnect_error::DisconnectError;
use super::find_module_folder::find_module_folder;
use super::keep_folder::keep_folder;
use super::move_git_folder::move_git_folder;
use super::remove_home_repository::remove_home_repository;
use super::remove_submodule::remove_submodule;
use crate::multirepo::constants::{GIT_DIRECTORY, GITMODULES_FILE};
use crate::multirepo::list_worktrees::list_worktrees;
use crate::multirepo::migration_journal::MigrationJournal;
use crate::multirepo::steps::repair_worktrees::repair_worktrees;
use crate::programs::program_runner::ProgramRunner;
use crate::workspace::constants::{HOME_CONFIG_FILE, REPOSITORIES_DIRECTORY};

/// Takes a repository out of a home: its line in `office.yml`, its submodule when the home is a git
/// repository, and its folder, which is moved aside as a whole repository and never deleted. A folder that
/// couldn't work after the move is refused before anything changes. The `journal` knows how to take each
/// change back. Answers where the folder is kept.
pub async fn remove_repository(
    programs: &ProgramRunner,
    home: &Path,
    name: &str,
    journal: &mut MigrationJournal,
) -> Result<PathBuf, DisconnectError> {
    let folder = home.join(REPOSITORIES_DIRECTORY).join(name);
    let module = find_module_folder(home, name)?;
    let worktrees = list_worktrees(programs, &folder).await?;
    let listed_folder = folder.canonicalize()?;

    let config_file = home.join(HOME_CONFIG_FILE);
    journal.back_up(&config_file)?;
    let git = home.join(GIT_DIRECTORY);
    let is_repository = git.is_dir();
    if is_repository {
        for file in [home.join(GITMODULES_FILE), git.join("config"), git.join("index")] {
            if file.exists() {
                journal.back_up(&file)?;
            } else {
                journal.expect_file(&file)?;
            }
        }
    }
    remove_home_repository(&config_file, name)?;
    if is_repository {
        remove_submodule(programs, home, name).await?;
    }

    let kept = keep_folder(home, name, journal)?;
    if let Some(module) = module {
        move_git_folder(programs, home, &module, &kept, journal).await?;
    }
    let moved_worktrees: Vec<PathBuf> = worktrees
        .iter()
        .map(|worktree| {
            worktree
                .strip_prefix(&listed_folder)
                .map_or_else(|_| worktree.clone(), |inside| kept.join(inside))
        })
        .collect();
    repair_worktrees(&kept, &moved_worktrees, programs, journal).await?;

    Ok(kept)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::{Path, PathBuf};

    use tempfile::TempDir;

    use super::remove_repository;
    use crate::connect::add_home_repository::add_home_repository;
    use crate::connect::disconnect_error::DisconnectError;
    use crate::multirepo::constants::HOME_GITIGNORE;
    use crate::multirepo::migration_journal::MigrationJournal;
    use crate::multirepo::steps::add_submodule::add_submodule;
    use crate::programs::constants::GIT;
    use crate::programs::program_error::ProgramError;
    use crate::programs::program_runner::ProgramRunner;
    use crate::programs::run_program::run_program;

    const HOME: &str = "office:\n  name: Example Office\n\n# By their folder's name\nrepos:\n";

    const SHOP: &str = "  shop:\n    github: example-org/shop\n";

    const BLOG: &str = "  # Tells about the shop\n  blog:\n    github: example-org/blog\n";

    const DOCS: &str = "  docs:\n    github: example-org/docs\n";

    const CHANGED_FILES: [&str; 4] = ["office.yml", ".gitmodules", ".git/config", ".git/index"];

    /// The files of a home that say which repositories it has, and that its owner may have written in.
    const SETTINGS_FILES: [&str; 3] = ["office.yml", ".gitmodules", ".git/config"];

    struct Home {
        folder: TempDir,
        programs: ProgramRunner,
    }

    impl Home {
        /// A home with `shop` and `blog` as the office adds them: each holds its own git folder.
        async fn start() -> Self {
            let home = Self {
                folder: tempfile::tempdir().unwrap(),
                programs: ProgramRunner::new(|program, args, directory| {
                    Box::pin(run_program(program, args, directory))
                }),
            };
            let root = home.root();
            fs::create_dir(&root).unwrap();
            git(&root, &["init", "--quiet", "-b", "main"]).await;
            fs::write(root.join(".gitignore"), HOME_GITIGNORE).unwrap();
            fs::write(root.join("office.yml"), format!("{HOME}{SHOP}{BLOG}")).unwrap();
            for name in ["shop", "blog"] {
                home.add(name).await;
            }
            git(&root, &["add", "--all"]).await;
            git(&root, &["commit", "--quiet", "-m", "chore: start the office"]).await;

            home
        }

        /// The same home after a clone with its submodules: git keeps their git folders in its own.
        async fn start_with_modules() -> Self {
            let home = Self::start().await;
            git(&home.root(), &["submodule", "absorbgitdirs"]).await;

            home
        }

        async fn add(&self, name: &str) {
            let root = self.root();
            let repository = root.join("repos").join(name);
            fs::create_dir_all(&repository).unwrap();
            git(&repository, &["init", "--quiet", "-b", "main"]).await;
            fs::write(repository.join("app.txt"), name).unwrap();
            git(&repository, &["add", "--all"]).await;
            git(
                &repository,
                &["commit", "--quiet", "-m", &format!("feat: open the {name}")],
            )
            .await;
            let commit = git(&repository, &["rev-parse", "HEAD"]).await;
            let url = format!("https://github.com/example-org/{name}.git");
            add_submodule(&self.programs, &root, name, &url, &commit).await.unwrap();
        }

        /// Connects one more repository the way the office does, after the ones the home has, and leaves
        /// the commit open.
        async fn connect(&self, name: &str) {
            add_home_repository(&self.root().join("office.yml"), name, &format!("example-org/{name}")).unwrap();
            self.add(name).await;
        }

        fn root(&self) -> PathBuf {
            self.folder.path().join("home")
        }

        fn settings(&self) -> [String; 3] {
            SETTINGS_FILES.map(|file| fs::read_to_string(self.root().join(file)).unwrap())
        }

        async fn remove(&self, name: &str, journal: &mut MigrationJournal) -> Result<PathBuf, DisconnectError> {
            remove_repository(&self.programs, &self.root(), name, journal).await
        }

        async fn submodules(&self) -> Vec<String> {
            git(&self.root(), &["submodule", "status"])
                .await
                .lines()
                .map(|line| line.split_whitespace().nth(1).unwrap().to_owned())
                .collect()
        }

        /// What an undo has to bring back: the files the steps change, and every file of the repository's
        /// folder and of the git folder the home keeps for it.
        fn read(&self) -> BTreeMap<PathBuf, Vec<u8>> {
            let root = self.root();
            let mut files = BTreeMap::new();
            for file in CHANGED_FILES {
                files.insert(PathBuf::from(file), fs::read(root.join(file)).unwrap());
            }
            for folder in ["repos/shop", ".git/modules/shop"] {
                read_folder(&root, &root.join(folder), &mut files);
            }

            files
        }
    }

    fn read_folder(root: &Path, folder: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                read_folder(root, &path, files);
            } else {
                files.insert(path.strip_prefix(root).unwrap().to_path_buf(), fs::read(&path).unwrap());
            }
        }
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

    fn programs_failing_at(step: &'static str) -> ProgramRunner {
        ProgramRunner::new(move |program, args, directory| {
            Box::pin(async move {
                if args.iter().any(|arg| arg == step) {
                    return Err(ProgramError::Failed {
                        command: args.join(" "),
                        output: "the disk is full".to_owned(),
                    });
                }

                run_program(program, args, directory).await
            })
        })
    }

    /// A submodule's lines in `.gitmodules`, as the office writes them.
    fn module(name: &str) -> String {
        let url = format!("https://github.com/example-org/{name}.git");
        format!("[submodule \"{name}\"]\n\tpath = repos/{name}\n\turl = {url}\n\tignore = all\n")
    }

    /// A submodule's lines in the home's `.git/config`, as git writes them.
    fn setting(name: &str) -> String {
        format!("[submodule \"{name}\"]\n\turl = https://github.com/example-org/{name}.git\n\tactive = true\n")
    }

    async fn assert_is_the_shop_with_its_draft(kept: &Path) {
        assert_is_whole_with_its_draft(kept, "shop").await;
    }

    /// Git answers in any folder under a home, so that a folder is a repository of its own is told by
    /// where git finds its top and by the history it shows, which the home doesn't have.
    async fn assert_is_whole_with_its_draft(kept: &Path, name: &str) {
        assert!(kept.join(".git").is_dir());
        let top = git(kept, &["rev-parse", "--show-toplevel"]).await;
        assert_eq!(PathBuf::from(top), kept.canonicalize().unwrap());
        assert_eq!(
            git(kept, &["log", "--format=%s"]).await,
            format!("feat: open the {name}")
        );
        assert_eq!(git(kept, &["status", "--porcelain"]).await, "?? draft.txt");
        let settings = git(kept, &["config", "--local", "--name-only", "--list"]).await;
        assert!(!settings.contains("core.worktree"), "{settings}");
    }

    #[tokio::test]
    async fn takes_a_submodule_out_and_keeps_its_folder_as_a_repository_of_its_own() {
        let home = Home::start_with_modules().await;
        let root = home.root();
        assert!(root.join("repos/shop/.git").is_file());
        assert!(root.join(".git/modules/shop").is_dir());
        fs::write(root.join("repos/shop/draft.txt"), "not saved yet").unwrap();
        let mut journal = MigrationJournal::begin(&root).unwrap();

        let kept = home.remove("shop", &mut journal).await.unwrap();
        journal.commit().unwrap();

        assert_eq!(kept, root.join(".state/disconnected/shop"));
        assert_eq!(home.submodules().await, ["repos/blog"]);
        let modules = fs::read_to_string(root.join(".gitmodules")).unwrap();
        assert!(
            modules.contains("[submodule \"blog\"]") && !modules.contains("shop"),
            "{modules}"
        );
        let settings = fs::read_to_string(root.join(".git/config")).unwrap();
        assert!(
            settings.contains("[submodule \"blog\"]") && !settings.contains("shop"),
            "{settings}"
        );
        assert_eq!(
            fs::read_to_string(root.join("office.yml")).unwrap(),
            format!("{HOME}{BLOG}")
        );
        assert!(!root.join("repos/shop").exists());
        assert!(!root.join(".git/modules/shop").exists());
        assert!(root.join(".git/modules/blog").is_dir());
        assert_is_the_shop_with_its_draft(&kept).await;
        assert_eq!(
            git(&root, &["diff", "--cached", "--name-only", "--ignore-submodules=none"]).await,
            ".gitmodules\nrepos/shop"
        );
    }

    #[tokio::test]
    async fn takes_out_a_repository_that_holds_its_own_git_folder() {
        let home = Home::start().await;
        let root = home.root();
        assert!(root.join("repos/shop/.git").is_dir());
        fs::write(root.join("repos/shop/draft.txt"), "not saved yet").unwrap();
        let mut journal = MigrationJournal::begin(&root).unwrap();

        let kept = home.remove("shop", &mut journal).await.unwrap();
        journal.commit().unwrap();

        assert_eq!(home.submodules().await, ["repos/blog"]);
        assert!(!fs::read_to_string(root.join(".gitmodules")).unwrap().contains("shop"));
        assert!(!fs::read_to_string(root.join(".git/config")).unwrap().contains("shop"));
        assert!(!root.join("repos/shop").exists());
        assert_is_the_shop_with_its_draft(&kept).await;
    }

    #[tokio::test]
    async fn leaves_the_home_as_it_was_before_the_repository_that_was_connected_last() {
        for home in [Home::start().await, Home::start_with_modules().await] {
            let root = home.root();
            let before = home.settings();
            home.connect("docs").await;
            assert_ne!(home.settings(), before);
            fs::write(root.join("repos/docs/draft.txt"), "not saved yet").unwrap();
            let mut journal = MigrationJournal::begin(&root).unwrap();

            let kept = home.remove("docs", &mut journal).await.unwrap();
            journal.commit().unwrap();

            assert_eq!(home.settings(), before);
            assert_eq!(home.submodules().await, ["repos/blog", "repos/shop"]);
            assert_eq!(
                git(&root, &["status", "--porcelain", "--ignore-submodules=none"]).await,
                ""
            );
            assert!(!root.join("repos/docs").exists());
            assert_is_whole_with_its_draft(&kept, "docs").await;
        }
    }

    #[tokio::test]
    async fn takes_each_of_three_repositories_out_and_leaves_what_the_files_say_of_the_others() {
        let names = ["shop", "blog", "docs"];
        for (name, office_file) in [
            ("shop", format!("{HOME}{BLOG}{DOCS}")),
            ("blog", format!("{HOME}{SHOP}  # Tells about the shop\n{DOCS}")),
            ("docs", format!("{HOME}{SHOP}{BLOG}")),
        ] {
            let home = Home::start().await;
            let root = home.root();
            home.connect("docs").await;
            let [_, modules, settings] = home.settings();
            assert_eq!(modules, names.map(module).concat());
            assert!(settings.contains(&setting(name)), "{settings}");
            fs::write(root.join("repos").join(name).join("draft.txt"), "not saved yet").unwrap();
            let mut journal = MigrationJournal::begin(&root).unwrap();

            let kept = home.remove(name, &mut journal).await.unwrap();
            journal.commit().unwrap();

            let others = names.into_iter().filter(|other| *other != name);
            assert_eq!(
                home.settings(),
                [
                    office_file,
                    others.clone().map(module).collect(),
                    settings.replace(&setting(name), "")
                ],
                "without {name}"
            );
            let mut left: Vec<String> = others.map(|other| format!("repos/{other}")).collect();
            left.sort();
            assert_eq!(home.submodules().await, left);
            assert_is_whole_with_its_draft(&kept, name).await;
        }
    }

    #[tokio::test]
    async fn takes_the_only_repository_out_and_leaves_a_home_without_submodules() {
        let home = Home::start().await;
        let root = home.root();
        let [_, _, settings] = home.settings();
        let without_any = settings.replace(&setting("shop"), "").replace(&setting("blog"), "");
        assert!(!without_any.contains("submodule"), "{without_any}");

        for name in ["shop", "blog"] {
            let mut journal = MigrationJournal::begin(&root).unwrap();
            home.remove(name, &mut journal).await.unwrap();
            journal.commit().unwrap();
        }

        assert_eq!(
            home.settings(),
            [
                HOME.strip_suffix("repos:\n").unwrap().to_owned(),
                String::new(),
                without_any
            ]
        );
        assert!(home.submodules().await.is_empty());
        assert_eq!(
            git(&root, &["diff", "--cached", "--name-only", "--ignore-submodules=none"]).await,
            ".gitmodules\nrepos/blog\nrepos/shop"
        );
        for name in ["shop", "blog"] {
            assert!(root.join(".state/disconnected").join(name).join(".git").is_dir());
        }
    }

    #[tokio::test]
    async fn takes_the_last_repository_out_of_a_home_that_git_does_not_track() {
        let home = Home::start().await;
        let root = home.root();
        fs::rename(root.join(".git"), home.folder.path().join("set-aside")).unwrap();
        fs::write(root.join("office.yml"), format!("{HOME}{SHOP}")).unwrap();
        fs::write(root.join("repos/shop/draft.txt"), "not saved yet").unwrap();
        let mut journal = MigrationJournal::begin(&root).unwrap();

        let kept = home.remove("shop", &mut journal).await.unwrap();
        journal.commit().unwrap();

        assert_eq!(
            fs::read_to_string(root.join("office.yml")).unwrap(),
            HOME.strip_suffix("repos:\n").unwrap()
        );
        assert!(!root.join(".git").exists());
        assert_is_the_shop_with_its_draft(&kept).await;
    }

    #[tokio::test]
    async fn puts_everything_back_byte_for_byte_when_a_later_step_fails() {
        let home = Home::start_with_modules().await;
        let root = home.root();
        fs::write(root.join("repos/shop/draft.txt"), "not saved yet").unwrap();
        let before = home.read();
        assert!(before.contains_key(Path::new(".git/modules/shop/HEAD")));
        let mut journal = MigrationJournal::begin(&root).unwrap();

        let kept = home.remove("shop", &mut journal).await.unwrap();
        assert!(kept.join(".git").is_dir());
        journal.undo_all().unwrap();

        assert_eq!(home.read(), before);
        assert!(!root.join(".state").exists());
        assert_eq!(home.submodules().await, ["repos/blog", "repos/shop"]);
        assert_eq!(
            git(&root.join("repos/shop"), &["status", "--porcelain"]).await,
            "?? draft.txt"
        );
        assert_eq!(git(&root, &["status", "--porcelain"]).await, "");
    }

    #[tokio::test]
    async fn puts_everything_back_byte_for_byte_wherever_git_fails() {
        let home = Home::start_with_modules().await;
        let root = home.root();
        fs::write(root.join("repos/shop/draft.txt"), "not saved yet").unwrap();
        let before = home.read();

        for step in ["rm", "--remove-section", "add", "--unset-all"] {
            let mut journal = MigrationJournal::begin(&root).unwrap();

            let failure = remove_repository(&programs_failing_at(step), &root, "shop", &mut journal).await;
            journal.undo_all().unwrap();

            assert!(
                matches!(failure, Err(DisconnectError::Program(_))),
                "{step}: {failure:?}"
            );
            assert_eq!(home.read(), before, "{step}");
            assert!(!root.join(".state").exists(), "{step}");
        }
        assert_eq!(home.submodules().await, ["repos/blog", "repos/shop"]);
    }

    #[tokio::test]
    async fn puts_the_owners_unsaved_list_of_submodules_back_when_git_refuses_to_go_on() {
        let home = Home::start_with_modules().await;
        let root = home.root();
        let modules = root.join(".gitmodules");
        let with_a_note = format!("{}# Asked the shop's team\n", fs::read_to_string(&modules).unwrap());
        fs::write(&modules, with_a_note).unwrap();
        let before = home.read();
        let mut journal = MigrationJournal::begin(&root).unwrap();

        let failure = home.remove("shop", &mut journal).await;
        journal.undo_all().unwrap();

        assert!(matches!(failure, Err(DisconnectError::Program(_))), "{failure:?}");
        assert_eq!(home.read(), before);
        assert!(!root.join(".state").exists());
        assert_eq!(home.submodules().await, ["repos/blog", "repos/shop"]);
        assert_eq!(git(&root, &["status", "--porcelain"]).await, "M .gitmodules");
    }

    #[tokio::test]
    async fn keeps_the_folder_beside_an_earlier_one_of_the_same_name() {
        let home = Home::start_with_modules().await;
        let root = home.root();
        fs::create_dir_all(root.join(".state/disconnected/shop")).unwrap();
        fs::write(root.join(".state/disconnected/shop/earlier.txt"), "of last year").unwrap();
        fs::write(root.join("repos/shop/draft.txt"), "not saved yet").unwrap();
        let mut journal = MigrationJournal::begin(&root).unwrap();

        let kept = home.remove("shop", &mut journal).await.unwrap();
        journal.commit().unwrap();

        assert_eq!(kept, root.join(".state/disconnected/shop-2"));
        assert_is_the_shop_with_its_draft(&kept).await;
        assert_eq!(
            fs::read_to_string(root.join(".state/disconnected/shop/earlier.txt")).unwrap(),
            "of last year"
        );
    }

    #[tokio::test]
    async fn refuses_a_folder_that_would_not_work_elsewhere_before_anything_changes() {
        let home = Home::start_with_modules().await;
        let root = home.root();
        let elsewhere = home.folder.path().join("elsewhere");
        fs::rename(root.join(".git/modules/shop"), &elsewhere).unwrap();
        fs::write(
            root.join("repos/shop/.git"),
            format!("gitdir: {}\n", elsewhere.display()),
        )
        .unwrap();
        let before: Vec<Vec<u8>> = CHANGED_FILES.map(|file| fs::read(root.join(file)).unwrap()).into();
        let mut journal = MigrationJournal::begin(&root).unwrap();

        let refusal = home.remove("shop", &mut journal).await;
        journal.commit().unwrap();

        assert!(matches!(refusal, Err(DisconnectError::Unmovable(_))), "{refusal:?}");
        let after: Vec<Vec<u8>> = CHANGED_FILES.map(|file| fs::read(root.join(file)).unwrap()).into();
        assert_eq!(after, before);
        assert!(root.join("repos/shop/app.txt").is_file());
        assert!(!root.join(".state").exists());
    }

    #[tokio::test]
    async fn refuses_a_folder_the_office_does_not_know_and_leaves_it_where_it_is() {
        let home = Home::start().await;
        let root = home.root();
        fs::create_dir_all(root.join("repos/notes")).unwrap();
        git(&root.join("repos/notes"), &["init", "--quiet", "-b", "main"]).await;
        let before = fs::read(root.join("office.yml")).unwrap();
        let mut journal = MigrationJournal::begin(&root).unwrap();

        let refusal = home.remove("notes", &mut journal).await;
        journal.undo_all().unwrap();

        assert!(
            matches!(&refusal, Err(DisconnectError::NotConnected(name)) if name == "notes"),
            "{refusal:?}"
        );
        assert_eq!(fs::read(root.join("office.yml")).unwrap(), before);
        assert!(root.join("repos/notes/.git").is_dir());
        assert_eq!(home.submodules().await, ["repos/blog", "repos/shop"]);
    }

    #[tokio::test]
    async fn keeps_a_worktree_of_the_repository_working_and_takes_that_back_too() {
        let home = Home::start_with_modules().await;
        let root = home.root();
        let worktree = home.folder.path().join("shop-side");
        let shop = root.join("repos/shop");
        git(
            &shop,
            &["worktree", "add", "--quiet", "-b", "side", &worktree.to_string_lossy()],
        )
        .await;
        let mut journal = MigrationJournal::begin(&root).unwrap();

        let kept = home.remove("shop", &mut journal).await.unwrap();

        assert_eq!(git(&worktree, &["log", "--format=%s"]).await, "feat: open the shop");
        assert_eq!(git(&worktree, &["status", "--porcelain"]).await, "");
        let listed = git(&kept, &["worktree", "list", "--porcelain"]).await;
        assert!(listed.contains("shop-side") && !listed.contains("prunable"), "{listed}");

        journal.undo_all().unwrap();

        assert_eq!(git(&worktree, &["status", "--porcelain"]).await, "");
        let listed = git(&shop, &["worktree", "list", "--porcelain"]).await;
        assert!(listed.contains("shop-side") && !listed.contains("prunable"), "{listed}");
    }
}
