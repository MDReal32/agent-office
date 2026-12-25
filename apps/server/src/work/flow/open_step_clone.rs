use std::path::PathBuf;

use super::constants::READING_BRANCH;
use super::step_error::StepError;
use crate::work::repository::constants::OFFICE_BRANCH_PREFIX;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::tasks::task_phase::TaskPhase;
use crate::work::tasks::work_task::WorkTask;

/// The folder a step works in. A builder keeps its own until its task is merged, so its session can go
/// on; every other step starts from the commit it is about, unless it was only interrupted.
pub async fn open_step_clone(repository: &ProjectRepository, task: &mut WorkTask) -> Result<PathBuf, StepError> {
    let integration = repository.commit_of("HEAD").await?;
    let (purpose, branch, start) = match task.phase {
        TaskPhase::Learn | TaskPhase::Plan => ("plan", READING_BRANCH.to_owned(), integration),
        TaskPhase::Build | TaskPhase::Fix => {
            let branch = format!("{OFFICE_BRANCH_PREFIX}task-{}", task.id);
            let published = repository.commit_of(&format!("refs/heads/{branch}")).await;
            ("build", branch, published.unwrap_or(integration))
        }
        TaskPhase::Review => (
            "review",
            READING_BRANCH.to_owned(),
            task.commit.clone().unwrap_or(integration),
        ),
        TaskPhase::TestLocally | TaskPhase::TestAlpha | TaskPhase::TestMobile => {
            let commit = match task.commit.take() {
                Some(commit) if task.phase != TaskPhase::TestLocally || task.clone.is_some() => commit,
                _ => integration,
            };
            task.commit = Some(commit.clone());
            ("test", format!("{OFFICE_BRANCH_PREFIX}tests-{}", task.id), commit)
        }
    };
    let folder_name = format!("{}-{purpose}", task.id);
    let goes_on = task.phase.is_building() || task.clone.is_some();
    let clone = match repository.find_clone(&folder_name).filter(|_| goes_on) {
        Some(clone) => {
            repository.update_clone(&clone).await?;
            clone
        }
        None => repository.open_clone(&folder_name, &branch, &start).await?,
    };
    task.clone = Some(clone.clone());
    task.branch = Some(branch);

    Ok(clone)
}
