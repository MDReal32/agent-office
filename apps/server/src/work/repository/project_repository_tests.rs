use std::path::Path;
use std::sync::Arc;

use tempfile::TempDir;
use tokio::sync::Mutex;

use crate::programs::constants::GIT;
use crate::programs::program_runner::ProgramRunner;
use crate::programs::run_program::run_program;
use crate::work::repository::constants::{CLONE_BASE_BRANCH, RELEASE_BRANCH};
use crate::work::repository::merge_outcome::MergeOutcome;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::repository::repository_error::RepositoryError;
use crate::workspace::project_config::ProjectConfig;
use crate::workspace::worktree_mode::WorktreeMode;

struct Project {
    folder: TempDir,
    repository: ProjectRepository,
}

impl Project {
    async fn start() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        git(root, &["init", "--quiet", "--bare", "-b", "main", "remote.git"]).await;
        git(root, &["clone", "--quiet", "remote.git", "checkout"]).await;
        let checkout = root.join("checkout");
        git(&checkout, &["config", "user.name", "Owner"]).await;
        git(&checkout, &["config", "user.email", "owner@example.com"]).await;
        write(&checkout, "app.txt", "one\n");
        write(&checkout, "e2e/first.txt", "a test\n");
        commit_and_push(&checkout, "first").await;
        let repository = ProjectRepository {
            name: "shop".to_owned(),
            config: ProjectConfig::default(),
            project_directory: checkout,
            folder: root.join("office"),
            programs: ProgramRunner::new(|program, args, directory| Box::pin(run_program(program, args, directory))),
            hub_lock: Mutex::new(()),
            worktrees: WorktreeMode::On,
            shared_folder: Arc::default(),
        };
        repository.refresh().await.unwrap();

        Self { folder, repository }
    }

    async fn remote(&self, arguments: &[&str]) -> String {
        git(&self.folder.path().join("remote.git"), arguments).await
    }
}

async fn git(directory: &Path, arguments: &[&str]) -> String {
    let arguments = ["-c", "commit.gpgsign=false"]
        .iter()
        .chain(arguments)
        .map(|&argument| argument.to_owned())
        .collect();
    run_program(GIT, arguments, directory.to_path_buf()).await.unwrap()
}

fn write(directory: &Path, path: &str, content: &str) {
    let file = directory.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, content).unwrap();
}

async fn commit_and_push(checkout: &Path, message: &str) {
    git(checkout, &["add", "--all"]).await;
    git(checkout, &["commit", "--quiet", "-m", message]).await;
    git(checkout, &["push", "--quiet", "origin", "HEAD:main"]).await;
}

#[tokio::test]
async fn takes_a_task_from_a_clone_to_the_integration_branch_and_leaves_the_owners_alone() {
    let project = Project::start().await;
    let repository = &project.repository;
    let main = project.remote(&["rev-parse", "main"]).await;
    let clone = repository
        .open_clone("1-build", "agent-office/shop-1", "HEAD")
        .await
        .unwrap();
    write(&clone, "app.txt", "two\n");

    let head = repository.commit_leftovers(&clone, "feat: two").await.unwrap();
    assert_eq!(repository.changed_files(&clone).await.unwrap(), ["app.txt"]);
    let published = repository.publish(&clone, "agent-office/shop-1").await.unwrap();
    let merged = repository.integrate(&published, "Merge the task").await.unwrap();

    assert_eq!(head, published);
    let integration = project.remote(&["rev-parse", "agent-office/integration"]).await;
    assert_eq!(merged, MergeOutcome::Merged(integration));
    assert_eq!(
        project.remote(&["show", "agent-office/integration:app.txt"]).await,
        "two"
    );
    assert_eq!(project.remote(&["rev-parse", "main"]).await, main);
}

#[tokio::test]
async fn refuses_to_push_to_the_owners_branch_or_one_that_is_not_its_own() {
    let project = Project::start().await;
    let main = project.remote(&["rev-parse", "main"]).await;

    for branch in ["main", "feature/somebody", "agent-office-like"] {
        let refused = project.repository.push(branch, "HEAD").await.unwrap_err();
        assert!(matches!(refused, RepositoryError::Refused(_)), "{refused}");
    }

    assert_eq!(project.remote(&["rev-parse", "main"]).await, main);
}

#[tokio::test]
async fn gives_a_clone_no_way_to_the_remote() {
    let project = Project::start().await;
    let clone = project
        .repository
        .open_clone("1-build", "agent-office/shop-1", "HEAD")
        .await
        .unwrap();

    assert_eq!(git(&clone, &["remote"]).await, "");
}

#[tokio::test]
async fn answers_a_conflict_with_its_files_and_leaves_the_integration_branch_as_it_was() {
    let project = Project::start().await;
    let repository = &project.repository;
    let mut heads = Vec::new();
    for (name, content) in [("1-build", "two\n"), ("2-build", "three\n")] {
        let branch = format!("agent-office/shop-{name}");
        let clone = repository.open_clone(name, &branch, "HEAD").await.unwrap();
        write(&clone, "app.txt", content);
        repository.commit_leftovers(&clone, "feat: a change").await.unwrap();
        heads.push(repository.publish(&clone, &branch).await.unwrap());
    }
    repository.integrate(&heads[0], "Merge the first").await.unwrap();
    let integration = repository.commit_of("HEAD").await.unwrap();

    let outcome = repository.integrate(&heads[1], "Merge the second").await.unwrap();

    assert_eq!(outcome, MergeOutcome::Conflict(vec!["app.txt".to_owned()]));
    assert_eq!(repository.commit_of("HEAD").await.unwrap(), integration);
}

#[tokio::test]
async fn keeps_published_commits_when_an_agent_rewrote_them() {
    let project = Project::start().await;
    let repository = &project.repository;
    let clone = repository
        .open_clone("1-build", "agent-office/shop-1", "HEAD")
        .await
        .unwrap();
    write(&clone, "app.txt", "two\n");
    repository.commit_leftovers(&clone, "feat: two").await.unwrap();
    let first = repository.publish(&clone, "agent-office/shop-1").await.unwrap();
    git(&clone, &["reset", "--quiet", "--hard", "HEAD~1"]).await;
    write(&clone, "app.txt", "three\n");
    repository.commit_leftovers(&clone, "feat: three").await.unwrap();

    repository.publish(&clone, "agent-office/shop-1").await.unwrap();

    assert_eq!(project.remote(&["show", "agent-office/shop-1:app.txt"]).await, "three");
    project
        .remote(&["merge-base", "--is-ancestor", &first, "agent-office/shop-1"])
        .await;
}

#[tokio::test]
async fn keeps_only_the_testers_files_of_a_test() {
    let project = Project::start().await;
    let repository = &project.repository;
    let clone = repository
        .open_clone("1-test", "agent-office/shop-tests-1", "HEAD")
        .await
        .unwrap();
    let start = repository.commit_in(&clone, "HEAD").await.unwrap();
    write(&clone, "app.txt", "changed by the tester\n");
    git(&clone, &["commit", "--quiet", "--all", "-m", "sneaky"]).await;
    write(&clone, "e2e/second.txt", "a new test\n");

    repository
        .commit_only(&clone, &start, &["e2e".to_owned()], "test: a new case")
        .await
        .unwrap();

    assert_eq!(repository.changed_files(&clone).await.unwrap(), ["e2e/second.txt"]);
}

#[tokio::test]
async fn brings_the_owners_commits_in_and_tells_them_from_the_agents() {
    let project = Project::start().await;
    let repository = &project.repository;
    let clone = repository
        .open_clone("1-build", "agent-office/shop-1", "HEAD")
        .await
        .unwrap();
    let checkout = repository.project_directory.clone();
    write(&checkout, ".github/workflows/deploy.yml", "on: push\n");
    write(&checkout, "e2e/first.txt", "the owner's test\n");
    commit_and_push(&checkout, "the owner's change").await;
    repository.git(&["fetch", "origin"], &repository.hub()).await.unwrap();
    repository.update_clone(&clone).await.unwrap();
    git(&clone, &["merge", "--quiet", "--no-edit", CLONE_BASE_BRANCH]).await;
    write(&clone, "app.txt", "two\n");
    repository.commit_leftovers(&clone, "feat: two").await.unwrap();

    assert_eq!(repository.changed_files(&clone).await.unwrap(), ["app.txt"]);

    write(&clone, "e2e/first.txt", "the builder's test\n");
    repository.commit_leftovers(&clone, "test: easier").await.unwrap();
    assert_eq!(
        repository.changed_files(&clone).await.unwrap(),
        ["app.txt", "e2e/first.txt"]
    );
    assert_eq!(repository.refresh().await.unwrap(), Vec::<String>::new());
    assert!(repository.read_file(".github/workflows/deploy.yml").is_some());
}

#[tokio::test]
async fn releases_again_after_the_owner_squashed_the_last_release() {
    let project = Project::start().await;
    let repository = &project.repository;
    repository
        .change_file("a.txt", "feat: a", |_| "a\n".to_owned())
        .await
        .unwrap();
    repository
        .move_release(&repository.commit_of("HEAD").await.unwrap())
        .await
        .unwrap();
    let checkout = repository.project_directory.clone();
    write(&checkout, "a.txt", "a\n");
    commit_and_push(&checkout, "the release, squashed").await;
    assert!(repository.refresh().await.unwrap().is_empty());
    repository
        .change_file("b.txt", "feat: b", |_| "b\n".to_owned())
        .await
        .unwrap();

    repository
        .move_release(&repository.commit_of("HEAD").await.unwrap())
        .await
        .unwrap();

    assert_eq!(project.remote(&["show", &format!("{RELEASE_BRANCH}:b.txt")]).await, "b");
}

#[tokio::test]
async fn says_when_a_project_has_nowhere_to_push() {
    let folder = tempfile::tempdir().unwrap();
    git(folder.path(), &["init", "--quiet"]).await;
    let repository = ProjectRepository {
        name: "shop".to_owned(),
        config: ProjectConfig::default(),
        project_directory: folder.path().to_path_buf(),
        folder: folder.path().join("office"),
        programs: ProgramRunner::new(|program, args, directory| Box::pin(run_program(program, args, directory))),
        hub_lock: Mutex::new(()),
        worktrees: WorktreeMode::On,
        shared_folder: Arc::default(),
    };

    let error = repository.refresh().await.unwrap_err();

    assert!(matches!(error, RepositoryError::Setup(_)), "{error}");
}

#[tokio::test]
async fn removes_a_merged_folder_only_when_all_in_it_is_pushed() {
    let project = Project::start().await;
    let repository = &project.repository;
    let clone = repository
        .open_step_folder("1-build", false, "agent-office/task-1", "HEAD")
        .await
        .unwrap();
    write(&clone, "app.txt", "two\n");
    let commit = repository.keep_work("1-build", &clone, "a task").await.unwrap();
    assert!(!repository.remove_merged_folder("1-build").await.unwrap(), "not merged");

    repository.publish(&clone, "agent-office/task-1").await.unwrap();
    repository.integrate(&commit, "Merge it").await.unwrap();
    write(&clone, "forgotten.txt", "not committed\n");
    assert!(
        !repository.remove_merged_folder("1-build").await.unwrap(),
        "not committed"
    );
    assert!(clone.join("forgotten.txt").exists());

    std::fs::remove_file(clone.join("forgotten.txt")).unwrap();
    assert!(repository.remove_merged_folder("1-build").await.unwrap());
    assert!(!clone.exists());
    assert_eq!(repository.find_kept_work("1-build").await, None);
}

#[tokio::test]
async fn keeps_a_tasks_work_when_the_shared_folder_goes_to_another() {
    let project = Project::start().await;
    let repository = &project.repository;
    let clone = repository
        .open_step_folder("1-build", true, "agent-office/task-1", "HEAD")
        .await
        .unwrap();
    write(&clone, "app.txt", "two\n");
    let commit = repository.keep_work("1-build", &clone, "a task").await.unwrap();
    assert_eq!(repository.find_step_folder("1-build"), Some(clone.clone()));

    let other = repository
        .open_step_folder("2-build", true, "agent-office/task-2", "HEAD")
        .await
        .unwrap();

    assert_eq!(other, clone);
    assert_eq!(repository.find_step_folder("1-build"), None);
    assert_eq!(std::fs::read_to_string(other.join("app.txt")).unwrap(), "one\n");
    let kept = repository.find_kept_work("1-build").await.unwrap();
    assert_eq!(kept, commit);
    let own = repository
        .open_step_folder("1-build", false, "agent-office/task-1", &kept)
        .await
        .unwrap();
    assert_eq!(std::fs::read_to_string(own.join("app.txt")).unwrap(), "two\n");
}
