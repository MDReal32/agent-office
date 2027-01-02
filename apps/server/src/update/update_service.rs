use std::sync::Arc;

use super::build_update::build_update;
use super::built_update::BuiltUpdate;
use super::constants::{MOST_TRIES, RETRY_SECONDS, UPDATE_ATTEMPT, UPDATE_TOPIC};
use super::list_new_features::list_new_features;
use super::update_attempt::UpdateAttempt;
use super::update_error::UpdateError;
use crate::work::flow::work_tools::WorkTools;
use crate::work::owner::owner_note::OwnerNote;
use crate::work::repository::project_repository::ProjectRepository;
use crate::workspace::update_config::UpdateConfig;

/// Finds and builds the office's newer versions: what the owner merged to the branch only they merge
/// to. Their merge is the yes to it, so nothing else is asked.
#[derive(Debug)]
pub struct UpdateService {
    pub tools: Arc<WorkTools>,
    pub config: UpdateConfig,
    /// The commit of the version that runs.
    pub running: Option<String>,
}

impl UpdateService {
    /// Looks once, and answers the newer version when there is one and it could be built.
    pub async fn look(&self) -> Result<Option<BuiltUpdate>, UpdateError> {
        let Some(repository) = self.tools.repository_of(&self.config.project) else {
            tracing::warn!(
                project = self.config.project,
                "the office is to be updated from an unknown project"
            );
            return Ok(None);
        };
        let commit = repository.newest_base_commit().await?;
        if self.runs(&repository, &commit).await {
            return Ok(None);
        }
        let attempt = self.attempt_at(&commit)?;
        if attempt.tries >= MOST_TRIES || self.tools.clock.now() < attempt.retry_at {
            return Ok(None);
        }
        let tries = attempt.tries + 1;
        self.tools.store.set_value(
            UPDATE_ATTEMPT,
            &UpdateAttempt {
                commit: commit.clone(),
                tries,
                retry_at: self.tools.clock.now() + RETRY_SECONDS,
            },
        )?;

        match build_update(&repository, &self.config, &commit).await {
            Ok(executable) => Ok(Some(BuiltUpdate {
                features: list_new_features(&self.tools, &repository, self.running.as_deref(), &commit).await?,
                executable,
                commit,
            })),
            Err(error) => {
                tracing::error!(commit, tries, %error, "the office's newest version can't be built");
                if tries == MOST_TRIES {
                    self.tools.tell_owner(self.describe_failure());
                }
                Ok(None)
            }
        }
    }

    /// Whether the version that runs is of `commit` or newer.
    async fn runs(&self, repository: &ProjectRepository, commit: &str) -> bool {
        match &self.running {
            Some(running) => running == commit || repository.is_part_of(commit, running).await,
            None => false,
        }
    }

    fn attempt_at(&self, commit: &str) -> rusqlite::Result<UpdateAttempt> {
        let last: Option<UpdateAttempt> = self.tools.store.value(UPDATE_ATTEMPT)?;

        Ok(last.filter(|attempt| attempt.commit == commit).unwrap_or_default())
    }

    fn describe_failure(&self) -> OwnerNote {
        let project = &self.config.project;

        OwnerNote::news(
            UPDATE_TOPIC,
            format!(
                "I couldn't build my newest version, so I stay on the one I have. Want us to look for the cause? \
                 Say “{project}: find out why the newest version can't be built”."
            ),
        )
    }
}
