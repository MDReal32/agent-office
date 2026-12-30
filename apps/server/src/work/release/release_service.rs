use std::sync::{Arc, Mutex, PoisonError};

use tokio::task::JoinHandle;

use super::constants::{RELEASE_RETRY, REPORTED_DAY_KEY};
use super::report_day::report_day;
use super::update_release::update_release;
use crate::work::flow::work_tools::WorkTools;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::tasks::feature_state::FeatureState;
use crate::work::text::parse_time_of_day::parse_time_of_day;

/// Opens and updates each project's release pull request as features pass, and tells the owner at the
/// end of the day. It works beside the steps, so a slow GitHub holds up none.
#[derive(Debug)]
pub struct ReleaseService {
    tools: Arc<WorkTools>,
    under_way: Mutex<Option<JoinHandle<()>>>,
}

impl ReleaseService {
    pub fn new(tools: Arc<WorkTools>) -> Self {
        Self {
            tools,
            under_way: Mutex::default(),
        }
    }

    pub fn is_busy(&self) -> bool {
        self.under_way
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .is_some_and(|handle| !handle.is_finished())
    }

    /// Sees to every project something passed in or whose day ended, unless it already does.
    pub fn look(&self) -> rusqlite::Result<()> {
        if self.is_busy() {
            return Ok(());
        }
        let mut due = Vec::new();
        for (name, repository) in &self.tools.projects().repositories {
            let has_ended = has_day_ended(&self.tools, name)?;
            if has_ended || has_passed(&self.tools, name)? {
                due.push((repository.clone(), has_ended));
            }
        }
        if due.is_empty() {
            return Ok(());
        }
        let tools = self.tools.clone();
        let handle = tokio::spawn(async move {
            for (repository, has_ended) in due {
                if let Err(error) = see_to(&tools, &repository, has_ended).await {
                    tracing::error!(%error, "a release can't be kept");
                }
            }
        });
        *self.under_way.lock().unwrap_or_else(PoisonError::into_inner) = Some(handle);

        Ok(())
    }
}

fn retry_key(project: &str) -> String {
    format!("release-waits-until:{project}")
}

fn has_passed(tools: &WorkTools, project: &str) -> rusqlite::Result<bool> {
    let waits_until: i64 = tools.store.value(&retry_key(project))?.unwrap_or_default();

    Ok(waits_until <= tools.clock.now()
        && tools
            .store
            .features()?
            .iter()
            .any(|feature| feature.project == project && feature.state == FeatureState::Passed))
}

fn has_day_ended(tools: &WorkTools, project: &str) -> rusqlite::Result<bool> {
    let Some(end) = parse_time_of_day(&tools.config.release_time) else {
        return Ok(false);
    };
    let reported: Option<String> = tools.store.value(&format!("{REPORTED_DAY_KEY}{project}"))?;

    Ok(tools.company_time().time() >= end && reported != Some(tools.today()))
}

async fn see_to(tools: &WorkTools, repository: &ProjectRepository, has_ended: bool) -> rusqlite::Result<()> {
    let project = &repository.name;
    let has_work = tools.store.features()?.iter().any(|feature| {
        feature.project == *project && matches!(feature.state, FeatureState::Passed | FeatureState::Released)
    });
    let release = if has_work {
        update_release(tools, repository).await
    } else {
        Ok(None)
    };
    if let Err(error) = &release {
        tracing::warn!(project, %error, "the release pull request can't be opened");
    }
    if !matches!(release, Ok(Some(_))) {
        let retry_at = tools.clock.now() + i64::try_from(RELEASE_RETRY.as_secs()).unwrap_or(i64::MAX);
        tools.store.set_value(&retry_key(project), &retry_at)?;
    }
    if !has_ended {
        return Ok(());
    }
    if let Some(note) = report_day(tools, project, &release)? {
        tools.tell_owner(note);
    }

    tools
        .store
        .set_value(&format!("{REPORTED_DAY_KEY}{project}"), &tools.today())
}
