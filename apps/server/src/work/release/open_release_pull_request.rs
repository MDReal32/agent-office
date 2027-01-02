use serde_json::Value;

use crate::programs::constants::GITHUB_CLI;
use crate::work::flow::step_error::StepError;
use crate::work::repository::constants::RELEASE_BRANCH;
use crate::work::repository::project_repository::ProjectRepository;

/// Gives the release pull request its text: the one at `known_url`, one already open that the office
/// lost track of, or a new one. Answers its address.
pub async fn open_release_pull_request(
    repository: &ProjectRepository,
    known_url: Option<String>,
    title: &str,
    body: &str,
) -> Result<String, StepError> {
    let base = repository.base_branch().await?;
    let open_url = match known_url {
        Some(url) => Some(url),
        None => find_open(repository, &base).await?,
    };
    if let Some(url) = open_url {
        run(repository, &["pr", "edit", &url, "--title", title, "--body", body]).await?;
        return Ok(url);
    }
    let printed = run(
        repository,
        &[
            "pr",
            "create",
            "--base",
            &base,
            "--head",
            RELEASE_BRANCH,
            "--title",
            title,
            "--body",
            body,
        ],
    )
    .await?;

    Ok(printed.lines().last().unwrap_or_default().trim().to_owned())
}

async fn find_open(repository: &ProjectRepository, base: &str) -> Result<Option<String>, StepError> {
    let printed = run(
        repository,
        &[
            "pr",
            "list",
            "--state",
            "open",
            "--base",
            base,
            "--head",
            RELEASE_BRANCH,
            "--json",
            "url",
        ],
    )
    .await?;

    Ok(serde_json::from_str::<Value>(&printed)
        .ok()
        .and_then(|answer| answer[0]["url"].as_str().map(str::to_owned)))
}

async fn run(repository: &ProjectRepository, arguments: &[&str]) -> Result<String, StepError> {
    repository
        .programs
        .run(GITHUB_CLI, arguments, &repository.hub())
        .await
        .map_err(|error| StepError::Unavailable(error.to_string()))
}
