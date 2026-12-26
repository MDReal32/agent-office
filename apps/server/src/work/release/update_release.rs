use super::constants::{RELEASE_KEY, RELEASE_TEXT_LENGTH};
use super::find_repository_page::find_repository_page;
use super::finish_ticket::finish_ticket;
use super::list_release_pictures::list_release_pictures;
use super::open_release_pull_request::open_release_pull_request;
use super::pull_request_state::PullRequestState;
use super::read_pull_request_state::read_pull_request_state;
use super::release_facts::ReleaseFacts;
use super::release_record::ReleaseRecord;
use super::reopen_for_conflicts::reopen_for_conflicts;
use super::write_release_text::write_release_text;
use crate::work::flow::step_error::StepError;
use crate::work::flow::work_tools::WorkTools;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::feature_state::FeatureState;
use crate::work::tasks::work_task::WorkTask;
use crate::work::text::cut_lines::cut_lines;
use crate::work::text::hide_secrets::hide_secrets;
use crate::work::text::one_line::one_line;
use crate::work::text::shorten::shorten;

const TITLE_LENGTH: usize = 200;

/// Brings the release pull request to everything that passed since the last release, and answers it
/// while it is open. Only the owner merges it.
pub async fn update_release(
    tools: &WorkTools,
    repository: &ProjectRepository,
) -> Result<Option<ReleaseRecord>, StepError> {
    let key = format!("{RELEASE_KEY}{}", repository.name);
    let mut record = tools.store.value::<Option<ReleaseRecord>>(&key)?.flatten();
    let state = match &record {
        Some(record) => Some(read_pull_request_state(repository, &record.pull_request_url).await?),
        None => None,
    };
    if state == Some(PullRequestState::Merged) {
        for feature in list_features(tools, &repository.name, &[FeatureState::Released])? {
            tools
                .store
                .change_feature(feature.id, |feature| feature.state = FeatureState::Shipped)?;
            finish_ticket(tools, repository, &feature).await;
        }
        tools.store.set_value(&key, &None::<ReleaseRecord>)?;
        record = None;
    }

    let features = list_features(tools, &repository.name, &[FeatureState::Passed, FeatureState::Released])?;
    let commits: Vec<String> = features
        .iter()
        .filter_map(|feature| feature.passed_commit.clone())
        .collect();
    let Some(commit) = repository.find_newest(&commits).await? else {
        return Ok(None);
    };
    let open = record.clone().filter(|_| state == Some(PullRequestState::Open));
    if record.is_some_and(|record| record.commit == commit) {
        return Ok(open);
    }
    if !repository.refresh().await?.is_empty() {
        let newest = features
            .iter()
            .find(|feature| feature.passed_commit.as_ref() == Some(&commit));
        if let Some(feature) = newest {
            reopen_for_conflicts(tools, &repository.name, feature.id)?;
        }
        return Ok(None);
    }

    let record = publish(tools, repository, &features, commit, open).await?;
    tools.store.set_value(&key, &Some(&record))?;
    for feature in &features {
        tools
            .store
            .change_feature(feature.id, |feature| feature.state = FeatureState::Released)?;
    }

    Ok(Some(record))
}

async fn publish(
    tools: &WorkTools,
    repository: &ProjectRepository,
    features: &[Feature],
    commit: String,
    open: Option<ReleaseRecord>,
) -> Result<ReleaseRecord, StepError> {
    let base = repository.base_commit().await?;
    let files = repository.files_between(&base, &commit).await?;
    let pictures = list_release_pictures(features);
    let kept: Vec<_> = pictures
        .iter()
        .map(|picture| (picture.file.clone(), picture.path.clone()))
        .collect();
    repository.publish_evidence(&kept).await?;
    let page = find_repository_page(&repository.remote_url().await?);
    let text = write_release_text(&ReleaseFacts {
        features,
        parked: &list_features(tools, &repository.name, &[FeatureState::Parked])?,
        cancelled: &list_features(tools, &repository.name, &[FeatureState::Cancelled])?,
        tasks: &list_unreleased_tasks(tools, repository, &base).await?,
        files: &files,
        pictures: &pictures,
        page: page.as_deref(),
    });
    let titles: Vec<String> = features.iter().map(|feature| one_line(&feature.title)).collect();
    repository.move_release(&commit).await?;
    let pull_request_url = open_release_pull_request(
        repository,
        open.map(|record| record.pull_request_url),
        &shorten(&format!("Release: {}", titles.join(", ")), TITLE_LENGTH),
        &cut_lines(&hide_secrets(&text), RELEASE_TEXT_LENGTH),
    )
    .await?;

    Ok(ReleaseRecord {
        pull_request_url,
        commit,
    })
}

async fn list_unreleased_tasks(
    tools: &WorkTools,
    repository: &ProjectRepository,
    base: &str,
) -> rusqlite::Result<Vec<WorkTask>> {
    let mut unreleased = Vec::new();
    for task in tools.store.tasks()? {
        let is_released = match &task.commit {
            Some(commit) => repository.is_part_of(commit, base).await,
            None => false,
        };
        if task.project == repository.name && !is_released {
            unreleased.push(task);
        }
    }

    Ok(unreleased)
}

fn list_features(tools: &WorkTools, project: &str, states: &[FeatureState]) -> rusqlite::Result<Vec<Feature>> {
    let mut features = tools.store.features()?;
    features.retain(|feature| feature.project == project && states.contains(&feature.state));

    Ok(features)
}
