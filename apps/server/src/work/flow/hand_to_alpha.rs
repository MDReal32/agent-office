use std::time::Duration;

use super::step_error::StepError;
use super::work_tools::WorkTools;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::tasks::work_task::WorkTask;
use crate::workspace::alpha_config::AlphaConfig;

const PAGE_TIMEOUT: Duration = Duration::from_secs(20);

const SHORT_COMMIT: usize = 7;

/// Gives alpha the commit under test, and answers whether alpha runs it by now: its version page shows
/// it, or without one the time it takes has passed.
pub async fn hand_to_alpha(
    tools: &WorkTools,
    repository: &ProjectRepository,
    alpha: &AlphaConfig,
    task: &WorkTask,
) -> Result<bool, StepError> {
    let now = tools.clock.now();
    let commit = match &task.commit {
        Some(commit) => commit.clone(),
        None => repository.commit_of("HEAD").await?,
    };
    let Some(deployed_at) = task.deployed_at else {
        if let Some(branch) = &alpha.branch {
            repository.push(branch, &commit).await?;
        }
        tools.change_running(task.id, |task| {
            task.commit = Some(commit);
            task.deployed_at = Some(now);
        })?;
        return Ok(false);
    };
    let is_over = now - deployed_at >= i64::try_from(alpha.wait_minutes * 60).unwrap_or(i64::MAX);
    let Some(version_url) = &alpha.version_url else {
        return Ok(is_over);
    };
    if shows_commit(&tools.http, version_url, &commit).await {
        return Ok(true);
    }
    if is_over {
        tools.change_running(task.id, |task| task.deployed_at = None)?;
        return Err(StepError::Blocked(format!(
            "alpha didn't show the commit to test within {} minutes; its deployment may have failed",
            alpha.wait_minutes
        )));
    }

    Ok(false)
}

async fn shows_commit(http: &reqwest::Client, url: &str, commit: &str) -> bool {
    let page = async {
        let response = http.get(url).timeout(PAGE_TIMEOUT).send().await?;
        response.error_for_status()?.text().await
    };
    match page.await {
        Ok(text) => commit.get(..SHORT_COMMIT).is_some_and(|commit| text.contains(commit)),
        Err(error) => {
            tracing::debug!(error = %error.without_url(), "alpha's version can't be read yet");
            false
        }
    }
}
