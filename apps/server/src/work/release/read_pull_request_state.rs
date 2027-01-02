use serde_json::Value;

use super::pull_request_state::PullRequestState;
use crate::programs::constants::GITHUB_CLI;
use crate::work::flow::step_error::StepError;
use crate::work::repository::project_repository::ProjectRepository;

pub async fn read_pull_request_state(repository: &ProjectRepository, url: &str) -> Result<PullRequestState, StepError> {
    let printed = repository
        .programs
        .run(GITHUB_CLI, &["pr", "view", url, "--json", "state"], &repository.hub())
        .await
        .map_err(|error| StepError::Unavailable(error.to_string()))?;

    serde_json::from_str::<Value>(&printed)
        .and_then(|answer| serde_json::from_value(answer["state"].clone()))
        .map_err(|error| StepError::Unavailable(format!("GitHub's answer on {url} can't be read: {error}")))
}
