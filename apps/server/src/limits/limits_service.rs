use std::path::PathBuf;
use std::sync::Arc;

use serde_json::json;
use tokio::sync::Mutex;
use tokio::time::Instant;

use super::constants::{IDLE_LIMITS_CACHE, LIMITS_CACHE, LIMITS_TIMEOUT};
use super::limits_reading::LimitsReading;
use super::plan_limits::PlanLimits;
use super::to_plan_limits::to_plan_limits;
use super::usage_response::UsageResponse;
use crate::claude::agent_session::AgentSession;
use crate::claude::claude_error::ClaudeError;
use crate::claude::claude_session_options::ClaudeSessionOptions;
use crate::claude::claude_starter::ClaudeStarter;
use crate::claude::constants::GET_USAGE;
use crate::claude::one_off_host::OneOffHost;
use crate::session::running_sessions::RunningSessions;
use crate::settings::environment::Environment;

/// Reads the plan's limits for the page, which asks again and again. A running session answers for
/// free; while none runs, a reading is kept for `IDLE_LIMITS_CACHE`, since Claude Code then has to be
/// started just for it. Limits that can't be read are shown as unavailable, and count as a reading.
#[derive(Debug)]
pub struct LimitsService {
    pub workspace_root: Arc<PathBuf>,
    pub agent_environment: Arc<Environment>,
    pub claude: ClaudeStarter,
    pub running: RunningSessions,
    pub last_reading: Mutex<Option<LimitsReading>>,
}

impl LimitsService {
    /// Callers at the same time wait for one reading and share it.
    pub async fn read(&self) -> PlanLimits {
        let mut last_reading = self.last_reading.lock().await;
        let running = self.running.any();
        let kept_for = if running.is_some() {
            LIMITS_CACHE
        } else {
            IDLE_LIMITS_CACHE
        };
        if let Some(reading) = last_reading
            .as_ref()
            .filter(|reading| reading.read_at.elapsed() < kept_for)
        {
            return reading.limits.clone().unwrap_or_default();
        }

        self.ask_and_keep(running, &mut last_reading).await.unwrap_or_default()
    }

    /// Reads the limits now, whatever the last reading said, and answers None when they can't be read.
    pub async fn read_fresh(&self) -> Option<PlanLimits> {
        let mut last_reading = self.last_reading.lock().await;

        self.ask_and_keep(self.running.any(), &mut last_reading).await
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
        let usage = match running {
            Some(session) => read_usage(session.as_ref()).await,
            None => self.start_and_read_usage().await,
        }
        .map_err(|error| error.to_string())?;
        let usage: UsageResponse = serde_json::from_value(usage).map_err(|error| error.to_string())?;

        Ok(to_plan_limits(usage))
    }

    async fn start_and_read_usage(&self) -> Result<serde_json::Value, ClaudeError> {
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

async fn read_usage(session: &dyn AgentSession) -> Result<serde_json::Value, ClaudeError> {
    session
        .request(json!({ "subtype": GET_USAGE, "skip_behaviors": true }))
        .await
}
