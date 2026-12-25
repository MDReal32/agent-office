use super::step_error::StepError;
use crate::work::brain::project_brain::ProjectBrain;
use crate::work::repository::project_repository::ProjectRepository;

/// Changes the project's brain where every later step reads it, on the integration branch.
pub async fn change_brain(
    repository: &ProjectRepository,
    message: &str,
    change: impl FnOnce(&mut ProjectBrain) + Send,
) -> Result<(), StepError> {
    repository
        .change_file(&repository.config.brain, message, |text| {
            let mut brain = text.map_or_else(ProjectBrain::empty, |text| ProjectBrain::read(&text));
            change(&mut brain);
            brain.text().to_owned()
        })
        .await?;

    Ok(())
}
