use super::add_new::add_new;
use super::step_scope::StepScope;
use crate::programs::constants::GITHUB_CLI;

/// Opens the pull request a reviewer decides on. The review doesn't need it, so when it can't be opened
/// the work goes on, and the release says so.
pub async fn open_internal_pull_request(step: &StepScope<'_>, branch: &str, summary: &str) -> Option<String> {
    let repository = step.repository;
    let body = format!("{summary}\n\nOne task of: {}", step.feature.title);
    let answer = repository
        .programs
        .run(
            GITHUB_CLI,
            &[
                "pr",
                "create",
                "--base",
                &repository.config.integration_branch,
                "--head",
                branch,
                "--title",
                &step.task.title,
                "--body",
                &body,
            ],
            &repository.hub(),
        )
        .await;
    let url = match answer {
        Ok(printed) => printed.lines().last().unwrap_or_default().trim().to_owned(),
        Err(error) => {
            tracing::warn!(%error, "an internal pull request can't be opened");
            let noted = step.change_feature(|feature| {
                add_new(
                    &mut feature.risks,
                    ["Some tasks were reviewed without a pull request, because one couldn't be opened.".to_owned()],
                );
            });
            if let Err(error) = noted {
                tracing::error!(%error, "a risk of a feature can't be kept");
            }
            return None;
        }
    };

    Some(url).filter(|url| url.starts_with("https://"))
}
