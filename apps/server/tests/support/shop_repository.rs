use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;

use agent_office::claude::claude_project_folder_name::claude_project_folder_name;
use agent_office::database::open_database::open_database;
use agent_office::settings::environment::Environment;

use super::constants::TEST_WORKSPACE;
use super::copy_test_workspace::copy_directory;

pub const SESSION_ID: &str = "5b1f8a52-0d3c-4f0e-9d55-1f2a3b4c5d6e";

/// A repository in the middle of someone's work, with an office that was set up in it: staged, changed,
/// untracked and ignored files, a stash, and a worktree inside it and one beside it.
pub struct ShopRepository {
    folder: tempfile::TempDir,
    pub root: PathBuf,
    pub outside: PathBuf,
    pub environment: Environment,
}

impl ShopRepository {
    pub fn create() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let parent = folder.path().canonicalize().unwrap();
        let root = parent.join("shop");
        copy_directory(Path::new(TEST_WORKSPACE), &root);
        write(&root, ".gitignore", ".env\n.worktrees/\nagent-office.db*\n");
        for file in ["changed", "staged", "deleted", "repos/list", "office.yml", "stashed"] {
            write(&root, file, "committed\n");
        }
        git(&root, &["init", "--quiet", "--initial-branch", "develop"]);
        git(&root, &["add", "--all"]);
        git(&root, &["commit", "--quiet", "--message", "start"]);
        write(&root, "stashed", "stashed\n");
        git(&root, &["stash", "--quiet"]);

        let outside = parent.join("shop hotfix");
        git(
            &root,
            &["worktree", "add", "--quiet", "-b", "inside", ".worktrees/inside"],
        );
        git(
            &root,
            &["worktree", "add", "--quiet", "-b", "outside", "../shop hotfix"],
        );
        for checkout in [&root, &root.join(".worktrees/inside"), &outside] {
            write(checkout, "changed", "changed, not staged\n");
            write(checkout, "staged", "staged\n");
            git(checkout, &["add", "staged"]);
            fs::remove_file(checkout.join("deleted")).unwrap();
            write(checkout, "new folder/untracked", "untracked\n");
        }
        write(&root, ".env", "SECRET=not-a-real-one\n");
        fs::set_permissions(root.join(".env"), fs::Permissions::from_mode(0o600)).unwrap();
        symlink("changed", root.join("link")).unwrap();
        symlink("nowhere", root.join("broken link")).unwrap();
        fs::create_dir(root.join("empty")).unwrap();
        fill_database(&root.join("agent-office.db"));
        let claude = parent.join("claude");
        write(
            &claude.join("projects").join(claude_project_folder_name(&root)),
            &format!("{SESSION_ID}.jsonl"),
            "{}\n",
        );

        Self {
            root,
            outside,
            environment: Environment::from_iter([
                ("CLAUDE_CONFIG_DIR".to_owned(), claude.display().to_string()),
                ("AGENT_OFFICE_GITHUB_CLIENT_ID".to_owned(), "Iv1.test-app".to_owned()),
                ("AGENT_OFFICE_GITHUB_CLIENT_SECRET".to_owned(), "test-secret".to_owned()),
            ]),
            folder,
        }
    }

    /// The folder that holds the repository, its worktree, its remote and Claude Code's files.
    pub fn parent(&self) -> &Path {
        self.folder.path()
    }

    /// Gives a checkout of the repository a remote beside it, and answers its address.
    pub fn add_remote(&self, checkout: &Path) -> String {
        let remote = self.root.with_file_name("shop.git").display().to_string();
        git(self.parent(), &["init", "--quiet", "--bare", &remote]);
        git(checkout, &["remote", "add", "origin", &remote]);
        git(checkout, &["push", "--quiet", "origin", "develop"]);

        remote
    }
}

fn write(folder: &Path, file: &str, text: &str) {
    let file = folder.join(file);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

fn fill_database(file: &Path) {
    let (connection, _) = open_database(file).unwrap();
    connection
        .execute_batch(&format!(
            r#"
            INSERT INTO work_tasks (body) VALUES ('{{"state":"interrupted"}}');
            INSERT INTO work_ideas (body) VALUES ('{{"title":"Gift cards"}}');
            INSERT INTO chat_messages (actor_id, text) VALUES ('owner', 'Hello');
            INSERT INTO pm_session (session_id) VALUES ('{SESSION_ID}');
            "#
        ))
        .unwrap();
}

/// Runs git as a test's owner does, and answers what it printed.
pub fn git(directory: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(directory)
        .args(["-c", "user.name=Octocat", "-c", "user.email=octocat@example.com"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    String::from_utf8_lossy(&output.stdout).trim_end().to_owned()
}
