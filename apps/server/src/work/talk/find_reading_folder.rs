use std::path::PathBuf;

use super::speaker::Speaker;
use super::turn::Turn;
use crate::work::flow::step_error::StepError;
use crate::work::flow::work_tools::WorkTools;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::repository::repository_error::RepositoryError;

/// The folder a colleague looks into for its answer: the asker's, or the project as it was merged. The
/// tester gets an empty one, for it judges the app and not the code.
pub fn find_reading_folder(
    tools: &WorkTools,
    repository: &ProjectRepository,
    turn: &Turn,
) -> Result<PathBuf, StepError> {
    if turn.speaker == Speaker::Tester {
        let folder = repository.folder.join("tester");

        return std::fs::create_dir_all(&folder)
            .and_then(|()| folder.canonicalize())
            .map_err(|source| {
                StepError::Repository(RepositoryError::Files {
                    action: format!("making {}", folder.display()),
                    source,
                })
            });
    }
    let asker = match &turn.question {
        Some(question) => tools.store.task(question.task_id)?,
        None => None,
    };

    Ok(asker
        .and_then(|task| task.clone)
        .filter(|clone| clone.is_dir())
        .unwrap_or_else(|| repository.hub()))
}
