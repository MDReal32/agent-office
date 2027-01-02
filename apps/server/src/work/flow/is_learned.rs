use crate::work::brain::project_brain::ProjectBrain;
use crate::work::repository::project_repository::ProjectRepository;

/// Whether the project has a brain that tells of it.
pub fn is_learned(repository: &ProjectRepository) -> bool {
    repository
        .read_file(&repository.config.brain)
        .is_some_and(|text| ProjectBrain::read(&text).is_learned())
}
