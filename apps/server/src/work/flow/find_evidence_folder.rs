use std::path::PathBuf;

use crate::work::repository::project_repository::ProjectRepository;
use crate::work::tasks::work_task::WorkTask;

/// Where a step's screenshots go: a folder for each kind of test and round, so the release shows only
/// those of the test that passed.
pub fn find_evidence_folder(repository: &ProjectRepository, task: &WorkTask) -> PathBuf {
    let step = task.phase.describe().replace(' ', "-");

    repository
        .evidence_folder(task.id)
        .join(format!("{step}-{}", task.test_rounds + 1))
}
