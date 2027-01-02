use std::path::PathBuf;

use crate::work::flow::step_error::StepError;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::repository::repository_error::RepositoryError;

/// The empty folder the tester talks from.
pub fn make_tester_folder(repository: &ProjectRepository) -> Result<PathBuf, StepError> {
    let folder = repository.folder.join("tester");

    std::fs::create_dir_all(&folder)
        .and_then(|()| folder.canonicalize())
        .map_err(|source| {
            StepError::Repository(RepositoryError::Files {
                action: format!("making {}", folder.display()),
                source,
            })
        })
}
