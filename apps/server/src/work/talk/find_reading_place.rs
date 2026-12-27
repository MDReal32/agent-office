use super::make_tester_folder::make_tester_folder;
use super::reading_place::ReadingPlace;
use super::speaker::Speaker;
use super::turn::Turn;
use crate::work::flow::step_error::StepError;
use crate::work::flow::work_tools::WorkTools;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::tasks::task_kind::TaskKind;
use crate::work::tasks::work_task::WorkTask;

/// What a colleague looks into for its answer: the work of the task that is asked about, or of the one
/// nearest to its merge when nobody asked, and the project as merged so far when there is none. The
/// tester gets an empty folder, for it judges the app and not the code.
pub fn find_reading_place(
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

    Ok(tasks
        .iter()
        .find_map(|task| open_work_of(repository, task))
        .unwrap_or_else(|| ReadingPlace {
            folder: repository.hub(),
            task_title: None,
        }))
}

fn list_open_builds(tools: &WorkTools, feature_id: i64) -> rusqlite::Result<Vec<WorkTask>> {
    let mut tasks = tools.store.tasks()?;
    tasks.retain(|task| task.feature_id == feature_id && task.kind == TaskKind::Build && !task.state.is_over());
    tasks.sort_by_key(|task| task.phase.steps_left());

    Ok(tasks)
}

/// The builder's clone stays until its work is merged, also between two steps.
fn open_work_of(repository: &ProjectRepository, task: &WorkTask) -> Option<ReadingPlace> {
    let folder = task
        .clone
        .clone()
        .filter(|clone| clone.is_dir())
        .or_else(|| repository.find_clone(&format!("{}-build", task.id)))?;

    Some(ReadingPlace {
        folder,
        task_title: Some(task.title.clone()),
    })
}
