use super::constants::READING_BRANCH;
use super::name_step_folder::name_step_folder;
use super::step_error::StepError;
use super::step_folder::StepFolder;
use crate::work::repository::constants::OFFICE_BRANCH_PREFIX;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::tasks::task_phase::TaskPhase;
use crate::work::tasks::work_task::WorkTask;

/// The folder a step works in. A builder goes on with what its earlier runs did until its task is
/// merged; every other step starts from the commit it is about, unless it was only interrupted.
pub async fn open_step_clone(repository: &ProjectRepository, task: &mut WorkTask) -> Result<StepFolder, StepError> {
    let goes_on = task.phase.is_building() || task.clone.is_some();
    let name = name_step_folder(task.id, task.phase);
    let (branch, start) = find_start(repository, task).await?;
    task.branch = Some(branch.clone());
    let hold = match repository.find_clone(&name).filter(|_| goes_on) {
        Some(_) => None,
        None => repository.claim_shared_folder().await,
    };
    let found = if hold.is_some() {
        repository.find_step_folder(&name)
    } else {
        repository.find_clone(&name)
    };
    if let Some(clone) = found.filter(|_| goes_on) {
        repository.update_clone(&clone).await?;
        task.clone = Some(clone.clone());
        return Ok(StepFolder { clone, hold });
    }

    let kept = if goes_on {
        repository.find_kept_work(&name).await
    } else {
        repository.forget_kept_work(&name).await?;
        None
    };
    let start = match kept {
        Some(kept) if !repository.is_part_of(&kept, &start).await => kept,
        _ => start,
    };
    let clone = repository
        .open_step_folder(&name, hold.is_some(), &branch, &start)
        .await?;
    task.clone = Some(clone.clone());

    Ok(StepFolder { clone, hold })
}

/// The branch of a step, and the commit it starts from when nothing of it is there yet.
async fn find_start(repository: &ProjectRepository, task: &mut WorkTask) -> Result<(String, String), StepError> {
    let integration = repository.commit_of("HEAD").await?;

    Ok(match task.phase {
        TaskPhase::Learn | TaskPhase::Plan => (READING_BRANCH.to_owned(), integration),
        TaskPhase::Build | TaskPhase::Fix => {
            let branch = format!("{OFFICE_BRANCH_PREFIX}task-{}", task.id);
            let published = repository.commit_of(&format!("refs/heads/{branch}")).await;
            (branch, published.unwrap_or(integration))
        }
        TaskPhase::Review => (READING_BRANCH.to_owned(), task.commit.clone().unwrap_or(integration)),
        TaskPhase::TestLocally | TaskPhase::TestAlpha | TaskPhase::TestMobile => {
            let commit = match task.commit.take() {
                Some(commit) if task.phase != TaskPhase::TestLocally || task.clone.is_some() => commit,
                _ => integration,
            };
            task.commit = Some(commit.clone());
            (format!("{OFFICE_BRANCH_PREFIX}tests-{}", task.id), commit)
        }
    })
}
