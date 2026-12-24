use std::path::{Path, PathBuf};
use std::sync::Arc;

use uuid::Uuid;

use super::constants::{HIRE_WORKTREE_PREFIX, REMOTE, REMOTE_HEAD};
use super::exceptions::base_config_missing::base_config_missing;
use super::exceptions::hire_failed::hire_failed;
use super::hire_change::HireChange;
use super::hire_description::HireDescription;
use super::read_pull_request_number::read_pull_request_number;
use crate::exceptions::http_exception::HttpException;
use crate::floor_plan::pull_request_link::PullRequestLink;
use crate::programs::constants::{GIT, GITHUB_CLI};
use crate::programs::program_error::ProgramError;
use crate::programs::program_runner::ProgramRunner;
use crate::roster::write_room_departments::write_room_departments;
use crate::workspace::constants::OFFICE_CONFIG_FILE;

/// Opens a hire's pull request with git and the GitHub CLI as this machine is signed in. The change is
/// made in a worktree of its own, branched from the remote's default branch, so the founder's checkout
/// and its uncommitted work are never touched.
#[derive(Debug)]
pub struct HirePullRequestService {
    pub workspace_root: Arc<PathBuf>,
    pub programs: ProgramRunner,
}

impl HirePullRequestService {
    pub async fn read_base_branch(&self) -> Result<String, HttpException> {
        let head = self
            .git(&["symbolic-ref", "--short", REMOTE_HEAD], &self.workspace_root)
            .await
            .map_err(|error| {
                hire_failed(format!(
                    "{error} (`git remote set-head {REMOTE} --auto` tells git the default branch)"
                ))
            })?;

        head.strip_prefix(&format!("{REMOTE}/"))
            .map(str::to_owned)
            .ok_or_else(|| hire_failed(format!("git answered {head} instead of the default branch")))
    }

    pub async fn open(
        &self,
        change: &HireChange,
        base_branch: &str,
        description: &HireDescription,
    ) -> Result<PullRequestLink, HttpException> {
        self.git(&["fetch", REMOTE, base_branch], &self.workspace_root)
            .await
            .map_err(hire_failed)?;
        let worktree = std::env::temp_dir().join(format!("{HIRE_WORKTREE_PREFIX}{}", Uuid::new_v4()));
        let worktree_argument = worktree.to_string_lossy().into_owned();
        self.git(
            &[
                "worktree",
                "add",
                "-b",
                &description.branch,
                &worktree_argument,
                &format!("{REMOTE}/{base_branch}"),
            ],
            &self.workspace_root,
        )
        .await
        .map_err(hire_failed)?;
        let opened = self.commit_and_open(&worktree, change, base_branch, description).await;
        self.remove_worktree(&worktree_argument, &description.branch).await;

        opened
    }

    async fn commit_and_open(
        &self,
        worktree: &Path,
        change: &HireChange,
        base_branch: &str,
        description: &HireDescription,
    ) -> Result<PullRequestLink, HttpException> {
        write_change(worktree, change, base_branch)?;
        let agent_path = change.agent_path.to_string_lossy();
        let mut add = vec!["add", "--", &agent_path];
        if change.room.is_some() {
            add.push(OFFICE_CONFIG_FILE);
        }
        self.git(&add, worktree).await.map_err(hire_failed)?;
        self.git(&["commit", "-m", &description.commit_message], worktree)
            .await
            .map_err(hire_failed)?;
        self.git(&["push", "--set-upstream", REMOTE, &description.branch], worktree)
            .await
            .map_err(hire_failed)?;
        let url = self
            .programs
            .run(
                GITHUB_CLI,
                &[
                    "pr",
                    "create",
                    "--base",
                    base_branch,
                    "--head",
                    &description.branch,
                    "--title",
                    &description.title,
                    "--body",
                    &description.body,
                ],
                worktree,
            )
            .await
            .map_err(hire_failed)?;
        let number = read_pull_request_number(&url)
            .ok_or_else(|| hire_failed(format!("gh answered {url} instead of a pull request's link")))?;

        Ok(PullRequestLink { number, url })
    }

    async fn remove_worktree(&self, worktree: &str, branch: &str) {
        for arguments in [
            ["worktree", "remove", "--force", worktree].as_slice(),
            ["branch", "-D", branch].as_slice(),
        ] {
            if let Err(error) = self.git(arguments, &self.workspace_root).await {
                tracing::warn!(worktree, branch, %error, "a hire's worktree or branch was left behind");
            }
        }
    }

    async fn git(&self, arguments: &[&str], directory: &Path) -> Result<String, ProgramError> {
        self.programs.run(GIT, arguments, directory).await
    }
}

fn write_change(worktree: &Path, change: &HireChange, base_branch: &str) -> Result<(), HttpException> {
    let agent_path = worktree.join(&change.agent_path);
    if let Some(directory) = agent_path.parent() {
        std::fs::create_dir_all(directory).map_err(hire_failed)?;
    }
    std::fs::write(&agent_path, &change.agent_file).map_err(hire_failed)?;
    let Some(room) = &change.room else {
        return Ok(());
    };
    let config_file = worktree.join(OFFICE_CONFIG_FILE);
    if !config_file.exists() {
        return Err(base_config_missing(base_branch));
    }

    write_room_departments(&config_file, room)
}
