use std::path::PathBuf;
use std::sync::{Arc, MutexGuard, PoisonError};

use serde_json::{Value, json};
use tokio::sync::Mutex;
use tokio::time::Instant;

use super::ask_for_one_word::ask_for_one_word;
use super::constants::{IDLE_LIMITS_CACHE, LIMITS_CACHE, LIMITS_TIMEOUT};
use super::limits_reading::LimitsReading;
use super::plan_limits::PlanLimits;
use super::to_event_limits::to_event_limits;
use super::to_plan_limits::to_plan_limits;
use super::usage_response::UsageResponse;
use crate::claude::agent_session::AgentSession;
use crate::claude::claude_error::ClaudeError;
use crate::claude::claude_session_options::ClaudeSessionOptions;
use crate::claude::claude_starter::ClaudeStarter;
use crate::claude::constants::GET_USAGE;
use crate::claude::one_off_host::OneOffHost;
use crate::session::constants::CLAUDE_TOKEN_VARIABLE;
use crate::session::running_sessions::RunningSessions;
use crate::settings::environment::Environment;

/// Reads the plan's limits for the page, which asks again and again. A running session answers for
/// free; while none runs, a reading is kept for `IDLE_LIMITS_CACHE`, since Claude Code then has to be
/// started just for it. Limits that can't be read are shown as unavailable, and count as a reading.
/// A sign-in by token may not ask for the plan's usage, so there it is read from what comes with
/// Claude's answers.
#[derive(Debug)]
pub struct LimitsService {
    pub workspace_root: Arc<PathBuf>,
    pub agent_environment: Arc<Environment>,
    pub claude: ClaudeStarter,
    pub running: RunningSessions,
    pub last_reading: Mutex<Option<LimitsReading>>,
    /// The newest one that came with an answer.
    pub last_event: std::sync::Mutex<Option<LimitsReading>>,
}

impl LimitsService {
    /// Callers at the same time wait for one reading and share it.
    pub async fn read(&self) -> PlanLimits {
        let mut last_reading = self.last_reading.lock().await;
        let running = self.running.any();
        let kept_for = if running.is_some() && !self.is_token_sign_in() {
            LIMITS_CACHE
        } else {
            IDLE_LIMITS_CACHE
        };
        let last_event = self.lock_event().clone();
        let newest = [last_reading.clone(), last_event]
            .into_iter()
            .flatten()
            .max_by_key(|reading| reading.read_at)
            .filter(|reading| reading.read_at.elapsed() < kept_for);
        if let Some(reading) = newest {
            return reading.limits.unwrap_or_default();
        }

        self.ask_and_keep(running, &mut last_reading).await.unwrap_or_default()
    }

    /// Reads the limits now, whatever the last reading said, and answers None when they can't be read.
    pub async fn read_fresh(&self) -> Option<PlanLimits> {
        let mut last_reading = self.last_reading.lock().await;

        self.ask_and_keep(self.running.any(), &mut last_reading).await
    }

    /// Keeps what came with an answer of any session.
    pub fn note_event(&self, info: &Value) {
        if let Some(limits) = to_event_limits(info) {
            *self.lock_event() = Some(LimitsReading {
                limits: Some(limits),
                read_at: Instant::now(),
            });
        }
    }

    async fn ask_and_keep(
        &self,
        running: Option<Arc<dyn AgentSession>>,
        last_reading: &mut Option<LimitsReading>,
    ) -> Option<PlanLimits> {
        let limits = match tokio::time::timeout(LIMITS_TIMEOUT, self.ask(running)).await {
            Ok(Ok(limits)) => Some(limits),
            Ok(Err(reason)) => {
                tracing::warn!(reason, "the plan's limits can't be read");
                None
            }
            Err(_) => {
                tracing::warn!("the plan's limits can't be read in time");
                None
            }
        };
        *last_reading = Some(LimitsReading {
            limits: limits.clone(),
            read_at: Instant::now(),
        });

        limits
    }

    async fn ask(&self, running: Option<Arc<dyn AgentSession>>) -> Result<PlanLimits, String> {
        if self.is_token_sign_in() {
            return self.read_from_an_answer().await;
        }
        let usage = match running {
            Some(session) => read_usage(session.as_ref()).await,
            None => self.start_and_read_usage().await,
        }
        .map_err(|error| error.to_string())?;
        let usage: UsageResponse = serde_json::from_value(usage).map_err(|error| error.to_string())?;

        Ok(to_plan_limits(usage))
    }

    async fn read_from_an_answer(&self) -> Result<PlanLimits, String> {
        let usage = ask_for_one_word(&self.claude, &self.workspace_root, &self.agent_environment)
            .await
            .map_err(|error| error.to_string())?;

        usage
            .as_ref()
            .and_then(to_event_limits)
            .ok_or_else(|| "Claude's answer came without the plan's usage".to_owned())
    }

    fn is_token_sign_in(&self) -> bool {
        self.agent_environment.contains_key(CLAUDE_TOKEN_VARIABLE)
    }

    fn lock_event(&self) -> MutexGuard<'_, Option<LimitsReading>> {
        self.last_event.lock().unwrap_or_else(PoisonError::into_inner)
    }

    async fn start_and_read_usage(&self) -> Result<Value, ClaudeError> {
        let options = ClaudeSessionOptions {
            cwd: self.workspace_root.to_path_buf(),
            environment: self.agent_environment.as_ref().clone(),
            tools: Some(Vec::new()),
            is_one_off: true,
            ..ClaudeSessionOptions::default()
        };
        let connection = self.claude.start(options, Arc::new(OneOffHost)).await?;

        read_usage(connection.session.as_ref()).await
    }
}

async fn read_usage(session: &dyn AgentSession) -> Result<Value, ClaudeError> {
    session
        .request(json!({ "subtype": GET_USAGE, "skip_behaviors": true }))
        .await
}
