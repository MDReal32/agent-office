#![cfg(unix)]

mod support;

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use agent_office::claude::claude_project_folder_name::claude_project_folder_name;
use agent_office::database::open_database::open_database;
use agent_office::multirepo::add_missing_submodule::add_missing_submodule;
use agent_office::multirepo::create_home_or_put_back::create_home_or_put_back;
use agent_office::multirepo::folder_kind::FolderKind;
use agent_office::multirepo::look_at_folder::look_at_folder;
use agent_office::multirepo::migrate_or_put_back::migrate_or_put_back;
use agent_office::multirepo::migrated_office::MigratedOffice;
use agent_office::multirepo::multirepo_error::MultirepoError;
use agent_office::multirepo::put_back_unfinished::put_back_unfinished;
use agent_office::programs::program_error::ProgramError;
use agent_office::programs::program_runner::ProgramRunner;
use agent_office::programs::run_program::run_program;
use agent_office::settings::environment::Environment;
use agent_office::workspace::find_office_layout::find_office_layout;
use agent_office::workspace::office_layout::OfficeLayout;
use agent_office::workspace::workspace_error::WorkspaceError;
use support::folder_snapshot::{differences, folder_snapshot};
use support::shop_repository::{SESSION_ID, ShopRepository, git};
use tokio::sync::Notify;

fn machine_programs() -> ProgramRunner {
    ProgramRunner::new(|program, args, directory| Box::pin(run_program(program, args, directory)))
}

async fn migrate(
    root: &Path,
    environment: &Environment,
    programs: &ProgramRunner,
) -> Result<MigratedOffice, MultirepoError> {
    migrate_or_put_back(root, environment, programs, |_| Ok(())).await
}

async fn migrate_shop(shop: &ShopRepository) -> OfficeLayout {
    let mut migrated = migrate(&shop.root, &shop.environment, &machine_programs())
        .await
        .unwrap();
    assert!(migrated.can_start);
    migrated.journal.commit().unwrap();

    migrated.home
}

fn list(folder: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();

    names
}

/// The time of Claude Code's own folder of projects is left out: any session changes it.
fn assert_unchanged(before: &BTreeMap<String, String>, folder: &Path) {
    let mut changed = differences(before, &folder_snapshot(folder));
    changed.retain(|entry| !entry.starts_with("claude/projects: "));
    assert_eq!(changed, Vec::<String>::new());
}

fn read_value(database: &Path, query: &str) -> String {
    let (connection, _) = open_database(database).unwrap();

    connection.query_row(query, [], |row| row.get(0)).unwrap()
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Failure {
    Before,
    After,
}

/// Git fails at the call of the given number: instead of running, or once it has run.
fn programs_failing_at(call: usize, failure: Failure) -> (ProgramRunner, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = calls.clone();
    let programs = ProgramRunner::new(move |program, args, directory| {
        let fails = counted.fetch_add(1, Ordering::Relaxed) == call;
        Box::pin(async move {
            let command = format!("{program} {}", args.join(" "));
            if fails && failure == Failure::Before {
                return Err(ProgramError::Failed {
                    command,
                    output: "broken on purpose".to_owned(),
                });
            }
            let ran = run_program(program, args, directory).await;
            if fails {
                return Err(ProgramError::Failed {
                    command,
                    output: "broken on purpose".to_owned(),
                });
            }
            ran
        })
    });

    (programs, calls)
}

#[tokio::test]
async fn moves_a_repository_with_all_its_unfinished_work_into_a_home() {
    let shop = ShopRepository::create();
    let remote = shop.add_remote(&shop.root);
    let root = &shop.root;
    let inside = Path::new(".worktrees/inside");
    let status = |checkout: &Path| {
        git(
            checkout,
            &["status", "--porcelain=v2", "--branch", "--untracked-files=all"],
        )
    };
    let before = [status(root), status(&root.join(inside)), status(&shop.outside)];
    let mut files_before = folder_snapshot(root);

    let home = migrate_shop(&shop).await;

    let repository = root.join("repos/shop");
    assert_eq!(home, OfficeLayout::of_home(root, Some("repos/shop")));
    assert_eq!(
        list(root),
        [
            ".claude",
            ".git",
            ".gitignore",
            ".gitmodules",
            ".state",
            "office.yml",
            "repos"
        ]
    );
    assert_eq!(list(&root.join("repos")), ["shop"]);
    assert_eq!(
        [
            status(&repository),
            status(&repository.join(inside)),
            status(&shop.outside)
        ],
        before
    );
    assert_eq!(git(&repository, &["stash", "list"]).lines().count(), 1);

    let mut files_after = folder_snapshot(&repository);
    for files in [&mut files_before, &mut files_after] {
        files.remove("");
        files.retain(|file, _| !file.starts_with("agent-office.db") && !file.starts_with(".git/worktrees"));
        files.remove(".git").unwrap();
        files.remove(".git/index").unwrap();
        files.remove(".worktrees/inside/.git").unwrap();
    }
    assert_eq!(differences(&files_before, &files_after), Vec::<String>::new());

    assert_eq!(
        read_value(&home.database_file, "SELECT body FROM work_ideas"),
        r#"{"title":"Gift cards"}"#
    );
    assert_eq!(
        read_value(&home.database_file, "SELECT text FROM chat_messages"),
        "Hello"
    );
    assert!(!repository.join("agent-office.db").exists());
    let sessions = Path::new(&shop.environment["CLAUDE_CONFIG_DIR"]).join("projects");
    assert!(
        sessions
            .join(claude_project_folder_name(&repository))
            .join(format!("{SESSION_ID}.jsonl"))
            .exists()
    );

    assert_eq!(git(root, &["status", "--porcelain"]), "");
    assert_eq!(git(root, &["log", "--format=%s"]), "chore: create the office home");
    assert_eq!(
        git(root, &["ls-files"]).lines().collect::<Vec<_>>(),
        [
            ".claude/rules/projects.md",
            ".gitignore",
            ".gitmodules",
            "office.yml",
            "repos/shop"
        ]
    );
    assert_eq!(
        fs::read_to_string(root.join(".gitignore")).unwrap(),
        ".env\nworktrees/\n.state/\n"
    );
    let rule = fs::read_to_string(root.join(".claude/rules/projects.md")).unwrap();
    assert!(rule.starts_with("---\npaths:\n  - \"repos/*/**\"\n---\n"), "{rule}");
    assert!(rule.contains("`repos/*/.claude/rules/**/*.md`"), "{rule}");
    let submodule = |key: &str| {
        git(
            root,
            &["config", "--file", ".gitmodules", &format!("submodule.shop.{key}")],
        )
    };
    assert_eq!(
        [submodule("url"), submodule("path"), submodule("ignore")],
        [remote.as_str(), "repos/shop", "all"]
    );
    assert_eq!(find_office_layout(&repository.join("new folder")).unwrap(), home);
    assert_eq!(
        look_at_folder(&repository).await.unwrap(),
        FolderKind::Home(home.clone())
    );
}

#[tokio::test]
async fn puts_everything_back_whichever_git_call_fails() {
    let shop = ShopRepository::create();
    shop.add_remote(&shop.root);
    let before = folder_snapshot(shop.parent());

    for failure in [Failure::Before, Failure::After] {
        for call in 0.. {
            let (programs, calls) = programs_failing_at(call, failure);

            let migrated = migrate(&shop.root, &shop.environment, &programs).await;

            if calls.load(Ordering::Relaxed) <= call {
                assert!(call > 15, "only {call} calls");
                let mut migrated = migrated.unwrap();
                migrated.journal.undo_all().unwrap();
                assert_unchanged(&before, shop.parent());
                break;
            }
            if let Ok(mut migrated) = migrated {
                migrated.journal.undo_all().unwrap();
            }
            assert_unchanged(&before, shop.parent());
        }
    }
}

#[tokio::test]
async fn puts_everything_back_at_the_next_start_after_it_was_killed() {
    let shop = ShopRepository::create();
    shop.add_remote(&shop.root);
    let before = folder_snapshot(shop.parent());

    for call in 0.. {
        let is_there = Arc::new(Notify::new());
        let calls = Arc::new(AtomicUsize::new(0));
        let (arrived, counted) = (is_there.clone(), calls.clone());
        let programs = ProgramRunner::new(move |program, args, directory| {
            let is_last = counted.fetch_add(1, Ordering::Relaxed) == call;
            let arrived = arrived.clone();
            Box::pin(async move {
                let ran = run_program(program, args, directory).await;
                if is_last {
                    arrived.notify_one();
                    std::future::pending::<()>().await;
                }
                ran
            })
        });

        let migrated = tokio::select! {
            migrated = migrate(&shop.root, &shop.environment, &programs) => Some(migrated.unwrap()),
            () = is_there.notified() => None,
        };
        let is_over = migrated.is_some();
        drop(migrated);

        let is_begun = shop.root.join(".agent-office-migration").exists();
        if is_begun {
            assert!(matches!(
                find_office_layout(&shop.root),
                Err(WorkspaceError::Migrating(_))
            ));
        }
        let put_back = put_back_unfinished(&shop.root).unwrap();
        assert_eq!(put_back, is_begun.then(|| shop.root.clone()));
        assert_unchanged(&before, shop.parent());
        if is_over {
            break;
        }
    }
}

#[tokio::test]
async fn puts_back_what_has_moved_when_an_entry_cannot_move() {
    let shop = ShopRepository::create();
    let locked = shop.root.join("new folder");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();
    let before = folder_snapshot(shop.parent());

    let migrated = migrate(&shop.root, &shop.environment, &machine_programs()).await;

    let after = folder_snapshot(shop.parent());
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(
        matches!(&migrated, Err(MultirepoError::PutBack { cause, .. }) if matches!(**cause, MultirepoError::Files(_))),
        "{migrated:?}"
    );
    assert_eq!(differences(&before, &after), Vec::<String>::new());
}

#[tokio::test]
async fn adds_the_submodule_once_the_project_has_a_remote() {
    let shop = ShopRepository::create();
    let home = migrate_shop(&shop).await;
    let programs = machine_programs();
    let root = &shop.root;
    assert!(!root.join(".gitmodules").exists());
    assert_eq!(
        git(root, &["ls-files"]),
        ".claude/rules/projects.md\n.gitignore\noffice.yml"
    );
    assert!(!add_missing_submodule(&home, &programs).await.unwrap());

    let remote = shop.add_remote(&root.join("repos/shop"));
    fs::write(
        root.join("office.yml"),
        fs::read_to_string(root.join("office.yml")).unwrap() + "# More\n",
    )
    .unwrap();
    git(root, &["add", "office.yml"]);
    assert!(!add_missing_submodule(&home, &programs).await.unwrap());
    git(root, &["reset", "--quiet"]);

    assert!(add_missing_submodule(&home, &programs).await.unwrap());
    assert!(!add_missing_submodule(&home, &programs).await.unwrap());
    assert_eq!(
        git(root, &["config", "--file", ".gitmodules", "submodule.shop.url"]),
        remote
    );
    assert_eq!(git(root, &["status", "--porcelain"]), " M office.yml");
    assert_eq!(git(root, &["log", "--format=%s"]).lines().count(), 2);
}

#[tokio::test]
async fn writes_down_the_last_commit_that_others_can_get() {
    let shop = ShopRepository::create();
    shop.add_remote(&shop.root);
    let pushed = git(&shop.root, &["rev-parse", "HEAD"]);
    git(
        &shop.root,
        &["commit", "--quiet", "--allow-empty", "--message", "Only here"],
    );

    migrate_shop(&shop).await;

    let root = &shop.root;
    assert_eq!(git(root, &["rev-parse", "HEAD:repos/shop"]), pushed);
    assert_ne!(git(&root.join("repos/shop"), &["rev-parse", "HEAD"]), pushed);
    assert_eq!(git(root, &["status", "--porcelain"]), "");
    let clone = shop.parent().join("clone").display().to_string();
    git(
        shop.parent(),
        &[
            "-c",
            "protocol.file.allow=always",
            "clone",
            "--quiet",
            "--recurse-submodules",
            &root.display().to_string(),
            &clone,
        ],
    );
    assert_eq!(
        git(&Path::new(&clone).join("repos/shop"), &["rev-parse", "HEAD"]),
        pushed
    );
}

#[tokio::test]
async fn waits_with_the_submodule_until_a_commit_is_pushed() {
    let shop = ShopRepository::create();
    let remote = shop.parent().join("shop.git").display().to_string();
    git(shop.parent(), &["init", "--quiet", "--bare", &remote]);
    git(&shop.root, &["remote", "add", "origin", &remote]);

    let home = migrate_shop(&shop).await;

    let programs = machine_programs();
    assert_eq!(
        git(&shop.root, &["ls-files"]),
        ".claude/rules/projects.md\n.gitignore\noffice.yml"
    );
    assert!(!add_missing_submodule(&home, &programs).await.unwrap());
    git(
        &shop.root.join("repos/shop"),
        &["push", "--quiet", "origin", "HEAD:refs/heads/develop"],
    );
    assert!(add_missing_submodule(&home, &programs).await.unwrap());
}

#[tokio::test]
async fn moves_a_repository_without_an_office_or_a_commit() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap().join("new shop");
    fs::create_dir(&root).unwrap();
    fs::write(root.join("notes"), "").unwrap();
    git(&root, &["init", "--quiet"]);
    git(
        &root,
        &["remote", "add", "origin", "https://me:secret@git.example.com/shop.git"],
    );

    let migrated = migrate(&root, &Environment::new(), &machine_programs()).await.unwrap();

    assert!(!migrated.can_start);
    assert_eq!(
        list(&root),
        [".claude", ".git", ".gitignore", ".state", "office.yml", "repos"]
    );
    assert_eq!(list(&root.join("repos/new shop")), [".git", "notes"]);
    assert_eq!(
        find_office_layout(&root).unwrap().main_repository(),
        Some(root.join("repos/new shop").as_path())
    );
}

#[tokio::test]
async fn refuses_what_could_not_work_after_the_move_and_changes_nothing() {
    let shop = ShopRepository::create();
    let before = folder_snapshot(shop.parent());
    let programs = machine_programs();
    let git_elsewhere = Environment::from_iter([("GIT_DIR".to_owned(), "/elsewhere".to_owned())]);

    let refused = [
        migrate(&shop.outside, &shop.environment, &programs).await,
        migrate(&shop.root, &git_elsewhere, &programs).await,
    ];
    for refused in refused {
        assert!(matches!(refused, Err(MultirepoError::Unfit { .. })), "{refused:?}");
    }
    assert_unchanged(&before, shop.parent());

    git(&shop.root, &["remote", "add", "origin", "../shop.git"]);
    let before = folder_snapshot(shop.parent());
    let refused = migrate(&shop.root, &shop.environment, &programs).await;
    assert!(refused.unwrap_err().to_string().contains("relative path ../shop.git"));
    assert_unchanged(&before, shop.parent());
}

#[tokio::test]
async fn makes_an_empty_folder_a_home_and_leaves_it_empty_when_that_fails() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap();
    fs::write(root.join(".DS_Store"), "").unwrap();
    fs::create_dir(root.join(".idea")).unwrap();
    fs::write(root.join(".idea/misc.xml"), "").unwrap();
    assert_eq!(look_at_folder(&root).await.unwrap(), FolderKind::Empty(root.clone()));
    let before = folder_snapshot(&root);
    let environment = Environment::new();
    let (failing, _) = programs_failing_at(0, Failure::After);

    let failed = create_home_or_put_back(&root, &environment, &failing).await;
    assert!(matches!(failed, Err(MultirepoError::PutBack { .. })), "{failed:?}");
    assert_unchanged(&before, &root);

    let home = create_home_or_put_back(&root, &environment, &machine_programs())
        .await
        .unwrap();
    assert_eq!(
        list(&root),
        [
            ".DS_Store",
            ".claude",
            ".git",
            ".gitignore",
            ".idea",
            ".state",
            "office.yml",
            "repos"
        ]
    );
    assert_eq!(
        git(&root, &["ls-files"]),
        ".claude/rules/projects.md\n.gitignore\noffice.yml"
    );
    assert_eq!(look_at_folder(&root).await.unwrap(), FolderKind::Home(home));
}

#[test]
fn leaves_an_empty_folder_alone_when_there_is_no_terminal_to_set_it_up_in() {
    let folder = tempfile::tempdir().unwrap();
    let before = folder_snapshot(folder.path());

    let refused = Command::new(env!("CARGO_BIN_EXE_agent-office"))
        .args(["--multirepo", "--no-open"])
        .current_dir(folder.path())
        .stdin(Stdio::null())
        .output()
        .unwrap();

    assert!(!refused.status.success());
    assert!(refused.stdout.is_empty(), "{refused:?}");
    let said = String::from_utf8(refused.stderr).unwrap();
    assert!(said.contains("this isn't a terminal. Run it in one."), "{said}");
    assert_unchanged(&before, folder.path());
}

#[tokio::test]
async fn tells_a_repository_from_a_folder_of_something_else() {
    let shop = ShopRepository::create();
    let other: PathBuf = shop.parent().canonicalize().unwrap();

    assert_eq!(
        look_at_folder(&shop.root.join("new folder")).await.unwrap(),
        FolderKind::Repository(shop.root.clone())
    );
    assert_eq!(look_at_folder(&other).await.unwrap(), FolderKind::Other(other.clone()));
}
