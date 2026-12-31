use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::constants::{PREPARATION_RETRY, PROJECT_PREPARATIONS, REASON_LENGTH};
use super::note_prepared::note_prepared;
use super::prepare_project::prepare_project;
use super::project_preparation::ProjectPreparation;
use super::project_preparations::ProjectPreparations;
use super::running_preparation::RunningPreparation;
use crate::work::flow::work_tools::WorkTools;
use crate::work::tasks::task_phase::TaskPhase;
use crate::work::text::shorten::shorten;

/// Prepares the projects that weren't yet, one at a time.
#[derive(Debug, Default)]
pub struct PreparationService {
    running: Mutex<Option<RunningPreparation>>,
}

impl PreparationService {
    /// The project that is being prepared now.
    pub fn current(&self) -> Option<String> {
        self.lock()
            .as_ref()
            .filter(|running| !running.handle.is_finished())
            .map(|running| running.project.clone())
    }

    /// Breaks off the preparation under way, which is started again later.
    pub fn stop(&self) {
        if let Some(running) = self.lock().take() {
            running.handle.abort();
        }
    }

    pub fn preparation_of(&self, tools: &WorkTools, project: &str) -> rusqlite::Result<ProjectPreparation> {
        let mut preparations: ProjectPreparations = tools.store.value(PROJECT_PREPARATIONS)?.unwrap_or_default();

        Ok(preparations.remove(project).unwrap_or_default())
    }

    /// Gives what failed before the office's start another chance.
    pub fn retry_failed(&self, tools: &WorkTools) -> rusqlite::Result<()> {
        tools
            .store
            .change_value(PROJECT_PREPARATIONS, |preparations: &mut ProjectPreparations| {
                for preparation in preparations.values_mut().filter(|preparation| !preparation.is_done()) {
                    preparation.tries = 0;
                    preparation.retry_at = 0;
                }
            })
    }

    /// The next project to prepare of those that `may` be worked on. One whose task learns it already is
    /// left to that task.
    pub fn find_next(&self, tools: &WorkTools, may: impl Fn(&str) -> bool) -> rusqlite::Result<Option<String>> {
        if self.current().is_some() {
            return Ok(None);
        }
        let now = tools.clock.now();
        let preparations: ProjectPreparations = tools.store.value(PROJECT_PREPARATIONS)?.unwrap_or_default();
        let due: Vec<String> = tools
            .projects()
            .repositories
            .keys()
            .filter(|project| {
                preparations
                    .get(*project)
                    .is_none_or(|preparation| preparation.is_open() && preparation.retry_at <= now)
            })
            .cloned()
            .collect();
        if due.is_empty() {
            return Ok(None);
        }
        let tasks = tools.store.tasks()?;

        Ok(due.into_iter().find(|project| {
            may(project)
                && !tasks.iter().any(|task| {
                    task.project == *project
                        && task.phase == TaskPhase::Learn
                        && task.session_id.is_some()
                        && !task.state.is_over()
                })
        }))
    }

    pub fn start(&self, tools: &Arc<WorkTools>, project: String) {
        let (tools, name) = (tools.clone(), project.clone());
        let handle = tokio::spawn(async move {
            let kept = match prepare_project(&tools, &name).await {
                Ok(note) => note_prepared(&tools, &name, note),
                Err(reason) => note_failure(&tools, &name, &reason),
            };
            if let Err(error) = kept {
                tracing::error!(%error, project = name, "a project's preparation can't be kept");
            }
        });
        *self.lock() = Some(RunningPreparation { project, handle });
    }

    fn lock(&self) -> MutexGuard<'_, Option<RunningPreparation>> {
        self.running.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn note_failure(tools: &WorkTools, project: &str, reason: &str) -> rusqlite::Result<()> {
    tracing::warn!(reason, project, "a project can't be prepared yet");
    let now = tools.clock.now();

    tools
        .store
        .change_value(PROJECT_PREPARATIONS, |preparations: &mut ProjectPreparations| {
            let preparation = preparations.entry(project.to_owned()).or_default();
            preparation.tries += 1;
            preparation.retry_at = now + PREPARATION_RETRY * i64::from(preparation.tries);
            preparation.note = shorten(reason, REASON_LENGTH);
        })
}
