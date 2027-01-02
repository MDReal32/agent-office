use crate::work::flow::work_tools::WorkTools;
use crate::work::repository::project_repository::ProjectRepository;

/// The titles of the features `commit` holds and the running version doesn't.
pub async fn list_new_features(
    tools: &WorkTools,
    repository: &ProjectRepository,
    running: Option<&str>,
    commit: &str,
) -> rusqlite::Result<Vec<String>> {
    let Some(running) = running else {
        return Ok(Vec::new());
    };
    let mut titles = Vec::new();
    for feature in tools.store.features()? {
        let Some(passed) = feature.passed_commit.filter(|_| feature.project == repository.name) else {
            continue;
        };
        if repository.is_part_of(&passed, commit).await && !repository.is_part_of(&passed, running).await {
            titles.push(feature.title);
        }
    }

    Ok(titles)
}
