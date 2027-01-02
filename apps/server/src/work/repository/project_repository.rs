use std::path::{Path, PathBuf};
use std::sync::Arc;

use tokio::sync::Mutex;

use super::constants::{
    CLONE_BASE_BRANCH, CLONE_INTEGRATION_BRANCH, EVIDENCE_BRANCH, FALLBACK_AUTHOR, OFFICE_BRANCH_PREFIX,
    PROTECTED_PATHS, RELEASE_BRANCH, REMOTE, SAFE_GIT_OPTIONS,
};
use super::is_under::is_under;
use super::merge_outcome::MergeOutcome;
use super::repository_error::RepositoryError;
use crate::programs::constants::GIT;
use crate::programs::program_error::ProgramError;
use crate::programs::program_runner::ProgramRunner;
use crate::workspace::project_config::ProjectConfig;
use crate::workspace::worktree_mode::WorktreeMode;

type Outcome<T> = Result<T, RepositoryError>;

/// One project's repository in the office's own folder: the hub, which has the integration branch
/// checked out and is the only one that knows the remote, and a clone of the hub for each step. The
/// project's checkout is only asked where it was cloned from.
#[derive(Debug)]
pub struct ProjectRepository {
    pub name: String,
    pub config: ProjectConfig,
    pub project_directory: PathBuf,
    pub folder: PathBuf,
    pub programs: ProgramRunner,
    /// Held while the hub changes.
    pub hub_lock: Mutex<()>,
    pub worktrees: WorktreeMode,
    /// Held by the step that works in the shared folder.
    pub shared_folder: Arc<Mutex<()>>,
}

impl ProjectRepository {
    pub fn hub(&self) -> PathBuf {
        self.folder.join("hub")
    }

    pub fn evidence_folder(&self, task_id: i64) -> PathBuf {
        self.folder.join("evidence").join(task_id.to_string())
    }

    /// Every path an agent of any kind must leave alone.
    pub fn protected_paths(&self) -> Vec<String> {
        PROTECTED_PATHS
            .iter()
            .map(|&path| path.to_owned())
            .chain([self.config.brain.clone()])
            .collect()
    }

    /// Brings the hub up to date with the remote, making it and the integration branch when they
    /// aren't there. What the owner merged since comes into the integration branch, unless it
    /// conflicts, which is answered with the files.
    pub async fn refresh(&self) -> Outcome<Vec<String>> {
        let _changing = self.hub_lock.lock().await;
        let hub = self.hub();
        self.fetch_remote().await?;
        let base = self.base_branch().await?;
        let integration = self.config.integration_branch.as_str();
        if base == integration {
            return Err(RepositoryError::Setup(format!(
                "{}'s integration branch is {base}, the branch only the owner merges to",
                self.name
            )));
        }
        let remote_base = format!("{REMOTE}/{base}");
        let remote_integration = format!("{REMOTE}/{integration}");
        let is_remote = self.is_commit(&remote_integration, &hub).await;
        if !self.is_commit(&format!("refs/heads/{integration}"), &hub).await {
            let start = if is_remote { &remote_integration } else { &remote_base };
            self.git(&["branch", "--no-track", integration, start], &hub).await?;
        }
        self.git(&["checkout", "--force", integration], &hub).await?;
        if is_remote
            && let MergeOutcome::Conflict(files) =
                self.merge(&remote_integration, "Bring in the remote's commits").await?
        {
            return Err(RepositoryError::Setup(format!(
                "somebody else's commits on {integration} conflict with the office's in {}",
                files.join(", ")
            )));
        }
        let conflicts = match self.merge(&remote_base, &format!("Bring {base} in")).await? {
            MergeOutcome::Merged(_) => Vec::new(),
            MergeOutcome::Conflict(files) => files,
        };
        self.push(integration, "HEAD").await?;

        Ok(conflicts)
    }

    /// The commit that `reference` names in the hub.
    pub async fn commit_of(&self, reference: &str) -> Outcome<String> {
        self.commit_in(&self.hub(), reference).await
    }

    pub async fn commit_in(&self, directory: &Path, reference: &str) -> Outcome<String> {
        Ok(self
            .git(
                &["rev-parse", "--verify", &format!("{reference}^{{commit}}")],
                directory,
            )
            .await?)
    }

    /// A clone of its own for a step, on `branch` at `start`, with no way to the remote. The path is
    /// the canonical one, as Claude Code and the operating system name it.
    pub async fn open_clone(&self, folder_name: &str, branch: &str, start: &str) -> Outcome<PathBuf> {
        let _changing = self.hub_lock.lock().await;
        let hub = self.hub();
        let clones = Self::clones_folder(&self.folder);
        let clone = clones.join(folder_name);
        remove_folder(&clone)?;
        make_folder(&clones)?;
        self.git(
            &[
                "clone",
                "--quiet",
                "--shared",
                "--no-checkout",
                &text(&hub),
                &text(&clone),
            ],
            &self.folder,
        )
        .await?;
        self.git(&["checkout", "--quiet", "-B", branch, start], &clone).await?;
        self.git(&["remote", "remove", REMOTE], &clone).await?;
        for (setting, value) in [("commit.gpgsign", "false"), ("gc.auto", "0")] {
            self.git(&["config", setting, value], &clone).await?;
        }
        self.copy_author(&hub, &clone).await?;
        self.fetch_office_branches(&clone).await?;

        clone.canonicalize().map_err(|source| RepositoryError::Files {
            action: "opening a clone".to_owned(),
            source,
        })
    }

    /// Gives a clone the integration and base branches as they are now, under the office's names.
    pub async fn update_clone(&self, clone: &Path) -> Outcome<()> {
        let _changing = self.hub_lock.lock().await;

        self.fetch_office_branches(clone).await
    }

    pub fn remove_clone(&self, clone: &Path) -> Outcome<()> {
        if clone.starts_with(Self::clones_folder(&self.canonical_folder()?)) {
            remove_folder(clone)?;
        }

        Ok(())
    }

    /// Commits whatever a step left behind, and answers the clone's head.
    pub async fn commit_leftovers(&self, clone: &Path, message: &str) -> Outcome<String> {
        self.git(&["add", "--all"], clone).await?;
        self.commit_staged(clone, message).await?;

        self.commit_in(clone, "HEAD").await
    }

    /// Keeps only what lies under `paths` of all a step did since `start`, as one commit.
    pub async fn commit_only(&self, clone: &Path, start: &str, paths: &[String], message: &str) -> Outcome<String> {
        self.git(&["reset", "--quiet", "--mixed", start], clone).await?;
        for path in paths {
            let is_known = !self.git(&["ls-files", "--", path], clone).await?.is_empty();
            if is_known || clone.join(path).exists() {
                self.git(&["add", "--all", "--", path], clone).await?;
            }
        }
        self.commit_staged(clone, message).await?;

        self.commit_in(clone, "HEAD").await
    }

    /// The files a clone's head changes on the integration branch, leaving out what it only brought in
    /// from the base branch.
    pub async fn changed_files(&self, clone: &Path) -> Outcome<Vec<String>> {
        let own = self.diff(clone, &format!("{CLONE_INTEGRATION_BRANCH}...HEAD")).await?;
        let differing_from_base = self.diff(clone, &format!("{CLONE_BASE_BRANCH}..HEAD")).await?;
        let new_in_base = self
            .diff(clone, &format!("{CLONE_INTEGRATION_BRANCH}...{CLONE_BASE_BRANCH}"))
            .await?;

        Ok(own
            .into_iter()
            .filter(|file| differing_from_base.contains(file) || !new_in_base.contains(file))
            .collect())
    }

    pub fn find_forbidden(&self, files: &[String], paths: &[String]) -> Vec<String> {
        files.iter().filter(|file| is_under(file, paths)).cloned().collect()
    }

    /// Takes a clone's head into the hub as `branch` and pushes it. The remote keeps every commit it
    /// had: when an agent rewrote some, they are merged back without changing a file.
    pub async fn publish(&self, clone: &Path, branch: &str) -> Outcome<String> {
        let _changing = self.hub_lock.lock().await;
        let hub = self.hub();
        let local = format!("refs/heads/{branch}");
        if let Ok(published) = self.commit_of(&local).await
            && self
                .git(&["merge-base", "--is-ancestor", &published, "HEAD"], clone)
                .await
                .is_err()
        {
            self.git(&["fetch", "--quiet", &text(&hub), &local], clone).await?;
            self.git(
                &[
                    "merge",
                    "--quiet",
                    "-s",
                    "ours",
                    "-m",
                    "Keep the published commits",
                    "FETCH_HEAD",
                ],
                clone,
            )
            .await?;
        }
        self.git(&["fetch", "--quiet", &text(clone), &format!("HEAD:{local}")], &hub)
            .await?;
        self.push(branch, &local).await?;

        self.commit_of(&local).await
    }

    /// Merges exactly the commit a reviewer approved, and pushes the integration branch.
    pub async fn integrate(&self, commit: &str, message: &str) -> Outcome<MergeOutcome> {
        let _changing = self.hub_lock.lock().await;
        let outcome = self.merge(commit, message).await?;
        if let MergeOutcome::Merged(_) = outcome {
            self.push(&self.config.integration_branch, "HEAD").await?;
        }

        Ok(outcome)
    }

    pub fn read_file(&self, path: &str) -> Option<String> {
        std::fs::read_to_string(self.hub().join(path)).ok()
    }

    /// Changes a file of the office's own on the integration branch, from what it holds, or nothing
    /// when `change` answers the same.
    pub async fn change_file(
        &self,
        path: &str,
        message: &str,
        change: impl FnOnce(Option<String>) -> String + Send,
    ) -> Outcome<()> {
        self.change_files(message, |_| vec![(path.to_owned(), change(self.read_file(path)))])
            .await
    }

    /// Writes the files `change` answers from the integration branch's folder, all in one commit.
    pub async fn change_files(
        &self,
        message: &str,
        change: impl FnOnce(&Path) -> Vec<(String, String)> + Send,
    ) -> Outcome<()> {
        let _changing = self.hub_lock.lock().await;
        let hub = self.hub();
        let changed: Vec<_> = change(&hub)
            .into_iter()
            .filter(|(path, content)| self.read_file(path).as_ref() != Some(content))
            .collect();
        if changed.is_empty() {
            return Ok(());
        }
        for (path, content) in changed {
            let file = hub.join(&path);
            if let Some(folder) = file.parent() {
                make_folder(folder)?;
            }
            std::fs::write(&file, content).map_err(|source| RepositoryError::Files {
                action: format!("writing {path}"),
                source,
            })?;
            self.git(&["add", "--force", "--", &path], &hub).await?;
        }
        self.commit_staged(&hub, message).await?;

        self.push(&self.config.integration_branch, "HEAD").await
    }

    /// Which files differ between two commits of the hub.
    pub async fn files_between(&self, from: &str, to: &str) -> Outcome<Vec<String>> {
        self.diff(&self.hub(), &format!("{from}..{to}")).await
    }

    /// Where a step's clone lies, by its canonical path, when it is there.
    pub fn find_clone(&self, folder_name: &str) -> Option<PathBuf> {
        let clone = Self::clones_folder(&self.folder).join(folder_name);
        if !clone.join(".git").is_dir() {
            return None;
        }

        clone.canonicalize().ok()
    }

    /// The office's only way to change the remote. It pushes to its own, the integration and the alpha
    /// branch, never to the one only the owner merges to, and never over somebody's commits.
    pub async fn push(&self, branch: &str, commit: &str) -> Outcome<()> {
        let base = self.base_branch().await?;
        let is_own = branch.starts_with(OFFICE_BRANCH_PREFIX)
            || branch == self.config.integration_branch
            || self
                .config
                .alpha
                .as_ref()
                .is_some_and(|alpha| alpha.branch.as_deref() == Some(branch));
        if branch == base || !is_own {
            return Err(RepositoryError::Refused(branch.to_owned()));
        }
        self.git(
            &["push", "--quiet", REMOTE, &format!("{commit}:refs/heads/{branch}")],
            &self.hub(),
        )
        .await?;

        Ok(())
    }

    /// Moves the release branch on to a commit that passed. When the last release was merged in a way
    /// that left the branch behind, its commits are kept and the files are the new commit's.
    pub async fn move_release(&self, commit: &str) -> Outcome<()> {
        let _changing = self.hub_lock.lock().await;
        let hub = self.hub();
        let released = format!("{REMOTE}/{RELEASE_BRANCH}");
        let is_behind = !self.is_commit(&released, &hub).await
            || self
                .git(&["merge-base", "--is-ancestor", &released, commit], &hub)
                .await
                .is_ok();
        if is_behind {
            return self.push(RELEASE_BRANCH, commit).await;
        }
        let tree = format!("{commit}^{{tree}}");
        let merged = self
            .git(
                &[
                    "commit-tree",
                    &tree,
                    "-p",
                    &released,
                    "-p",
                    commit,
                    "-m",
                    "Release the tested commit",
                ],
                &hub,
            )
            .await?;

        self.push(RELEASE_BRANCH, &merged).await
    }

    /// The commit that holds all the others, out of commits of the integration branch.
    pub async fn find_newest(&self, commits: &[String]) -> Outcome<Option<String>> {
        let mut newest: Option<String> = None;
        for commit in commits {
            let is_newer = match &newest {
                None => true,
                Some(known) => self
                    .git(&["merge-base", "--is-ancestor", known, commit], &self.hub())
                    .await
                    .is_ok(),
            };
            if is_newer {
                newest = Some(commit.clone());
            }
        }

        Ok(newest)
    }

    /// Whether `whole` already holds `commit`.
    pub async fn is_part_of(&self, commit: &str, whole: &str) -> bool {
        self.git(&["merge-base", "--is-ancestor", commit, whole], &self.hub())
            .await
            .is_ok()
    }

    /// Asks the remote what the branch only the owner merges to holds now.
    pub async fn newest_base_commit(&self) -> Outcome<String> {
        let _changing = self.hub_lock.lock().await;
        self.fetch_remote().await?;

        self.base_commit().await
    }

    /// What the branch only the owner merges to held when the hub last asked the remote.
    pub async fn base_commit(&self) -> Outcome<String> {
        let base = self.base_branch().await?;

        self.commit_of(&format!("{REMOTE}/{base}")).await
    }

    /// Puts screenshots on the evidence branch, each at its path there, beside the ones it has.
    pub async fn publish_evidence(&self, pictures: &[(PathBuf, String)]) -> Outcome<()> {
        if pictures.is_empty() {
            return Ok(());
        }
        let _changing = self.hub_lock.lock().await;
        let hub = self.hub();
        let gallery = self.folder.join("gallery");
        remove_folder(&gallery)?;
        make_folder(&gallery)?;
        self.git(&["init", "--quiet", "-b", EVIDENCE_BRANCH], &gallery).await?;
        self.copy_author(&hub, &gallery).await?;
        let published = format!("refs/remotes/{REMOTE}/{EVIDENCE_BRANCH}");
        if self.is_commit(&published, &hub).await {
            self.git(&["fetch", "--quiet", &text(&hub), &published], &gallery)
                .await?;
            self.git(&["reset", "--quiet", "--hard", "FETCH_HEAD"], &gallery)
                .await?;
        }
        for (file, path) in pictures {
            let place = gallery.join(path);
            if let Some(folder) = place.parent() {
                make_folder(folder)?;
            }
            std::fs::copy(file, &place).map_err(|source| RepositoryError::Files {
                action: format!("copying {}", file.display()),
                source,
            })?;
        }
        self.git(&["add", "--all"], &gallery).await?;
        self.commit_staged(&gallery, "Add the screenshots of a release").await?;
        let local = format!("refs/heads/{EVIDENCE_BRANCH}");
        self.git(
            &["fetch", "--quiet", &text(&gallery), &format!("+{local}:{local}")],
            &hub,
        )
        .await?;
        self.push(EVIDENCE_BRANCH, &local).await?;

        remove_folder(&gallery)
    }

    pub async fn base_branch(&self) -> Outcome<String> {
        if let Some(base) = &self.config.base_branch {
            return Ok(base.clone());
        }
        let head = self
            .git(
                &["symbolic-ref", "--short", &format!("refs/remotes/{REMOTE}/HEAD")],
                &self.hub(),
            )
            .await
            .map_err(|_| {
                RepositoryError::Setup(format!(
                    "the default branch of {}'s remote isn't known; name it as base-branch in office.yml",
                    self.name
                ))
            })?;

        Ok(head.trim_start_matches(&format!("{REMOTE}/")).to_owned())
    }

    pub async fn remote_url(&self) -> Outcome<String> {
        Ok(self.git(&["remote", "get-url", REMOTE], &self.hub()).await?)
    }

    pub async fn git(&self, arguments: &[&str], directory: &Path) -> Result<String, ProgramError> {
        let arguments: Vec<&str> = SAFE_GIT_OPTIONS.iter().chain(arguments).copied().collect();

        self.programs.run(GIT, &arguments, directory).await
    }

    /// Brings what the hub knows of the remote up to date. The caller holds the hub's lock.
    async fn fetch_remote(&self) -> Outcome<()> {
        let hub = self.hub();
        if !hub.join(".git").exists() {
            self.make_hub().await?;
        }
        self.git(&["fetch", "--prune", REMOTE], &hub).await?;

        Ok(())
    }

    async fn make_hub(&self) -> Outcome<()> {
        let hub = self.hub();
        let url = self
            .git(&["remote", "get-url", REMOTE], &self.project_directory)
            .await
            .map_err(|_| {
                RepositoryError::Setup(format!(
                    "{} has no remote called {REMOTE}, so there is nowhere to push its work and open its pull requests",
                    self.name
                ))
            })?;
        remove_folder(&hub)?;
        make_folder(&self.folder)?;
        self.git(&["clone", "--quiet", &url, &text(&hub)], &self.project_directory)
            .await?;
        for (setting, value) in [("core.hooksPath", "/dev/null"), ("gc.auto", "0")] {
            self.git(&["config", setting, value], &hub).await?;
        }

        self.copy_author(&self.project_directory, &hub).await
    }

    async fn copy_author(&self, from: &Path, to: &Path) -> Outcome<()> {
        for (setting, fallback) in [("user.name", FALLBACK_AUTHOR.0), ("user.email", FALLBACK_AUTHOR.1)] {
            let value = self
                .git(&["config", setting], from)
                .await
                .unwrap_or_else(|_| fallback.to_owned());
            self.git(&["config", setting, &value], to).await?;
        }

        Ok(())
    }

    async fn fetch_office_branches(&self, clone: &Path) -> Outcome<()> {
        let base = self.base_branch().await?;
        self.git(
            &[
                "fetch",
                "--quiet",
                &text(&self.hub()),
                &format!("+refs/remotes/{REMOTE}/{base}:refs/heads/{CLONE_BASE_BRANCH}"),
                &format!(
                    "+refs/heads/{}:refs/heads/{CLONE_INTEGRATION_BRANCH}",
                    self.config.integration_branch
                ),
            ],
            clone,
        )
        .await?;

        Ok(())
    }

    async fn merge(&self, commit: &str, message: &str) -> Outcome<MergeOutcome> {
        let hub = self.hub();
        if self
            .git(&["merge-base", "--is-ancestor", commit, "HEAD"], &hub)
            .await
            .is_ok()
        {
            return Ok(MergeOutcome::Merged(self.commit_of("HEAD").await?));
        }
        let Err(error) = self
            .git(&["merge", "--quiet", "--no-ff", "-m", message, commit], &hub)
            .await
        else {
            return Ok(MergeOutcome::Merged(self.commit_of("HEAD").await?));
        };
        let conflicts = self.git(&["diff", "--name-only", "--diff-filter=U"], &hub).await?;
        self.git(&["reset", "--quiet", "--hard", "HEAD"], &hub).await?;
        if conflicts.is_empty() {
            return Err(error.into());
        }

        Ok(MergeOutcome::Conflict(conflicts.lines().map(str::to_owned).collect()))
    }

    async fn commit_staged(&self, directory: &Path, message: &str) -> Outcome<()> {
        let is_merging = self
            .git(&["rev-parse", "--quiet", "--verify", "MERGE_HEAD"], directory)
            .await
            .is_ok();
        if !is_merging && self.git(&["diff", "--cached", "--quiet"], directory).await.is_ok() {
            return Ok(());
        }
        self.git(&["commit", "--quiet", "--no-verify", "-m", message], directory)
            .await?;

        Ok(())
    }

    async fn diff(&self, directory: &Path, range: &str) -> Outcome<Vec<String>> {
        let files = self
            .git(
                &[
                    "-c",
                    "core.quotePath=false",
                    "diff",
                    "--name-only",
                    "--no-renames",
                    range,
                ],
                directory,
            )
            .await?;

        Ok(files.lines().map(str::to_owned).collect())
    }

    async fn is_commit(&self, reference: &str, directory: &Path) -> bool {
        self.commit_in(directory, reference).await.is_ok()
    }

    fn canonical_folder(&self) -> Outcome<PathBuf> {
        self.folder.canonicalize().map_err(|source| RepositoryError::Files {
            action: "finding the office's folder".to_owned(),
            source,
        })
    }
}

fn text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn make_folder(folder: &Path) -> Outcome<()> {
    std::fs::create_dir_all(folder).map_err(|source| RepositoryError::Files {
        action: format!("making {}", folder.display()),
        source,
    })
}

fn remove_folder(folder: &Path) -> Outcome<()> {
    if !folder.exists() {
        return Ok(());
    }

    std::fs::remove_dir_all(folder).map_err(|source| RepositoryError::Files {
        action: format!("removing {}", folder.display()),
        source,
    })
}
