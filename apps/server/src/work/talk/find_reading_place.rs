use std::path::PathBuf;

use super::make_tester_folder::make_tester_folder;
use super::reading_place::ReadingPlace;
use super::speaker::Speaker;
use super::turn::Turn;
use crate::work::flow::constants::READING_BRANCH;
use crate::work::flow::name_reading_folder::name_reading_folder;
use crate::work::flow::name_step_folder::name_step_folder;
use crate::work::flow::step_error::StepError;
use crate::work::flow::work_tools::WorkTools;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::tasks::task_kind::TaskKind;
use crate::work::tasks::task_phase::TaskPhase;
use crate::work::tasks::work_task::WorkTask;

/// What a colleague looks into for its answer: the work of the task that is asked about, or of the one
/// nearest to its merge when nobody asked, and the project as merged so far when there is none. The
/// tester gets an empty folder, for it judges the app and not the code.
pub async fn find_reading_place(
    tools: &WorkTools,
    repository: &ProjectRepository,
    turn: &Turn,
) -> Result<ReadingPlace, StepError> {
    if turn.speaker == Speaker::Tester {
        return Ok(ReadingPlace {
            folder: make_tester_folder(repository)?,
            task_title: None,
        });
    }
    let tasks = match &turn.question {
        Some(question) => tools.store.task(question.task_id)?.into_iter().collect(),
        None => list_open_builds(tools, turn.feature.id)?,
    };

    for task in tasks {
        if let Some(folder) = open_work_of(repository, &task).await? {
            return Ok(ReadingPlace {
                folder,
                task_title: Some(task.title),
            });
        }
    }

    Ok(ReadingPlace {
        folder: repository.hub(),
        task_title: None,
    })
}

fn list_open_builds(tools: &WorkTools, feature_id: i64) -> rusqlite::Result<Vec<WorkTask>> {
    let mut tasks = tools.store.tasks()?;
    tasks.retain(|task| task.feature_id == feature_id && task.kind == TaskKind::Build && !task.state.is_over());
    tasks.sort_by_key(|task| task.phase.steps_left());

    Ok(tasks)
}

/// The folder the task's work lies in, or a copy of what its last run left when another task works there.
async fn open_work_of(repository: &ProjectRepository, task: &WorkTask) -> Result<Option<PathBuf>, StepError> {
    let built = name_step_folder(task.id, TaskPhase::Build);
    for name in [&name_step_folder(task.id, task.phase), &built] {
        if let Some(folder) = repository.find_settled_folder(name) {
            return Ok(Some(folder));
        }
    }
    let Some(kept) = repository.find_kept_work(&built).await else {
        return Ok(None);
    };
    let name = name_reading_folder(task.id);
    if let Some(copy) = repository.find_clone(&name)
        && repository
            .commit_in(&copy, "HEAD")
            .await
            .is_ok_and(|shown| shown == kept)
    {
        return Ok(Some(copy));
    }
    let copy = repository.open_clone(&name, READING_BRANCH, &kept).await?;

    Ok(Some(copy))
}
