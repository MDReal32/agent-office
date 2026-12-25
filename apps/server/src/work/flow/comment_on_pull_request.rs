use crate::programs::constants::GITHUB_CLI;
use crate::work::repository::project_repository::ProjectRepository;

pub async fn comment_on_pull_request(repository: &ProjectRepository, url: &str, problems: &[String]) {
    let points: Vec<String> = problems.iter().map(|problem| format!("- {problem}")).collect();
    let body = format!("Sent back:\n\n{}", points.join("\n"));
    let answer = repository
        .programs
        .run(GITHUB_CLI, &["pr", "comment", url, "--body", &body], &repository.hub())
        .await;
    if let Err(error) = answer {
        tracing::warn!(%error, "a review can't be written on its pull request");
    }
}
