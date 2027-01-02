use std::path::{Path, PathBuf};

use tokio::sync::OwnedMutexGuard;

use super::constants::{CLONES_FOLDER, KEPT_WORK, REMOTE, SHARED_FOLDER, SHARED_FOLDER_HOLDER};
use super::project_repository::ProjectRepository;
use super::repository_error::RepositoryError;
use crate::workspace::worktree_mode::WorktreeMode;

type Outcome<T> = Result<T, RepositoryError>;

/// Which folder a step works in: one of its own, or the project's shared one, which one agent has at a
/// time. What a run did is kept in the hub, so the shared folder can go to another task meanwhile.
impl ProjectRepository {
    /// Takes the shared folder for as long as the answer is held, when this project's steps use it and
    /// it is to be had.
    pub async fn claim_shared_folder(&self) -> Option<OwnedMutexGuard<()>> {
        match self.worktrees {
            WorktreeMode::On => None,
            WorktreeMode::Off => Some(self.shared_folder.clone().lock_owned().await),
            WorktreeMode::Auto => self.shared_folder.clone().try_lock_owned().ok(),
        }
    }

    /// The folder that holds a step's work now, its own or the shared one while that is still its.
    pub fn find_step_folder(&self, name: &str) -> Option<PathBuf> {
        self.find_clone(name).or_else(|| {
            let holder = std::fs::read_to_string(self.holder_file()).ok()?;
            if holder.trim() != name {
                return None;
            }

            self.find_clone(SHARED_FOLDER)
        })
    }

    /// The folder of a step whose agent is in it, or whose work stays in it until the task is merged.
    pub fn find_settled_folder(&self, name: &str) -> Option<PathBuf> {
        if self.shared_folder.try_lock().is_ok() {
            return self.find_clone(name);
        }

        self.find_step_folder(name)
    }

    /// A fresh folder for a step.
    pub async fn open_step_folder(&self, name: &str, is_shared: bool, branch: &str, start: &str) -> Outcome<PathBuf> {
        if !is_shared {
            return self.open_clone(name, branch, start).await;
        }
        let clone = self.open_clone(SHARED_FOLDER, branch, start).await?;
        std::fs::write(self.holder_file(), name).map_err(|source| RepositoryError::Files {
            action: "noting whose the shared folder is".to_owned(),
            source,
        })?;

        Ok(clone)
    }

    /// Commits all a step's folder holds and keeps the commit in the hub, which nobody else sees.
    pub async fn keep_work(&self, name: &str, clone: &Path, title: &str) -> Outcome<String> {
        let commit = self
            .commit_leftovers(clone, &format!("chore: save the work on {title}"))
            .await?;
        let _changing = self.hub_lock.lock().await;
        let source = clone.to_string_lossy();
        self.git(
            &["fetch", "--quiet", &source, &format!("+HEAD:{KEPT_WORK}{name}")],
            &self.hub(),
        )
        .await?;

        Ok(commit)
    }

    pub async fn find_kept_work(&self, name: &str) -> Option<String> {
        self.commit_of(&format!("{KEPT_WORK}{name}")).await.ok()
    }

    pub async fn forget_kept_work(&self, name: &str) -> Outcome<()> {
        if self.find_kept_work(name).await.is_some() {
            self.git(&["update-ref", "-d", &format!("{KEPT_WORK}{name}")], &self.hub())
                .await?;
        }

        Ok(())
    }

    /// Removes the folder of a task that is merged, unless something in it isn't committed or isn't on
    /// the remote's integration branch. Answers whether nothing had to be left.
    pub async fn remove_merged_folder(&self, name: &str) -> Outcome<bool> {
        if let Some(folder) = self.find_clone(name) {
            let is_committed = self.git(&["status", "--porcelain"], &folder).await?.is_empty();
            let head = self.commit_in(&folder, "HEAD").await?;
            if !is_committed || !self.is_pushed(&head).await {
                return Ok(false);
            }
            self.remove_clone(&folder)?;
        }
        if let Some(kept) = self.find_kept_work(name).await {
            if !self.is_pushed(&kept).await {
                return Ok(false);
            }
            self.forget_kept_work(name).await?;
        }

        Ok(true)
    }

    async fn is_pushed(&self, commit: &str) -> bool {
        let integration = format!("{REMOTE}/{}", self.config.integration_branch);

        self.is_part_of(commit, &integration).await
    }

    /// The folder in a project's own folder that holds every step's clone, the shared one too. A merged
    /// task's clone is gone from it, but the path it had is still under it.
    pub fn clones_folder(project_folder: &Path) -> PathBuf {
        project_folder.join(CLONES_FOLDER)
    }

    fn holder_file(&self) -> PathBuf {
        Self::clones_folder(&self.folder).join(SHARED_FOLDER_HOLDER)
    }
}
