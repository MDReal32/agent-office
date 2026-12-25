use super::step_error::StepError;
use super::step_scope::StepScope;
use crate::work::repository::merge_outcome::MergeOutcome;

/// Brings the tests a tester added into the integration branch, and nothing else it may have changed.
/// Answers the integration branch's head.
pub async fn keep_test_files(step: &StepScope<'_>, tested: &str) -> Result<String, StepError> {
    let repository = step.repository;
    let message = format!("test: cover {}", step.feature.title);
    let commit = repository
        .commit_only(step.clone, tested, &repository.config.qa_tests, &message)
        .await?;
    if commit != tested {
        let branch = step.task.branch.clone().unwrap_or_default();
        let published = repository.publish(step.clone, &branch).await?;
        let message = format!("Merge the tests of: {}", step.feature.title);
        if let MergeOutcome::Conflict(files) = repository.integrate(&published, &message).await? {
            return Err(StepError::Unavailable(format!(
                "the tester's tests conflict with others in {}",
                files.join(", ")
            )));
        }
    }

    Ok(repository.commit_of("HEAD").await?)
}
