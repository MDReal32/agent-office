use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::Value;

use super::allowance::Allowance;
use super::constants::{
    FAILED_READING_PAUSE, PAUSED_RECHECK_AGE, PROBE_MODEL, PROBE_PROMPT, READING_MAX_AGE, READING_REFRESH_AGE,
    UNKNOWN_LIMIT_PAUSE,
};
use super::decide_allowance::decide_allowance;
use super::find_resume_time::find_resume_time;
use super::note_plan_limits::note_plan_limits;
use super::note_rate_limit_event::note_rate_limit_event;
use super::usage_state::UsageState;
use crate::claude::claude_error::ClaudeError;
use crate::claude::claude_session_options::ClaudeSessionOptions;
use crate::claude::claude_starter::ClaudeStarter;
use crate::claude::messages::claude_message::ClaudeMessage;
use crate::claude::one_off_host::OneOffHost;
use crate::claude::user_message::user_message;
use crate::limits::constants::LIMITS_TIMEOUT;
use crate::limits::limits_service::LimitsService;
use crate::settings::environment::Environment;
use crate::work::clock::Clock;
use crate::workspace::usage_thresholds::UsageThresholds;

/// Watches the plan's usage for the work the office does by itself: from what every session says as
/// it works, and by asking when that is too old.
#[derive(Debug)]
pub struct UsageWatchService {
    pub thresholds: UsageThresholds,
    pub clock: Clock,
    pub limits: Arc<LimitsService>,
    pub claude: ClaudeStarter,
    pub workspace_root: Arc<PathBuf>,
    pub agent_environment: Arc<Environment>,
    pub state: Mutex<UsageState>,
    pub last_failure: Mutex<Option<i64>>,
}

impl UsageWatchService {
    pub fn note_event(&self, info: &Value) {
        note_rate_limit_event(&mut self.lock(), info, self.clock.now());
    }

    /// Claude refused to go on, on the backup model too, whatever the windows say.
    pub fn note_limit_hit(&self) {
        let now = self.clock.now();
        self.lock().limited_until = Some(now + UNKNOWN_LIMIT_PAUSE);
    }

    pub fn allowance(&self) -> Allowance {
        decide_allowance(&self.lock(), self.clock.now(), self.thresholds)
    }

    pub fn resume_time(&self) -> Option<i64> {
        find_resume_time(&self.lock(), self.clock.now(), self.thresholds)
    }

    pub fn usage(&self) -> UsageState {
        self.lock().clone()
    }

    /// Reads the usage again when the last reading is too old to go by, or a window started anew. A
    /// reading that failed changes nothing, so an old one runs out and stops new work.
    pub async fn refresh(&self) {
        let now = self.clock.now();
        if !self.is_due(now) {
            return;
        }
        let Some(limits) = self.limits.read_fresh().await else {
            *self.last_failure.lock().unwrap_or_else(PoisonError::into_inner) = Some(now);
            return;
        };
        note_plan_limits(&mut self.lock(), &limits, now);
        if self.allowance() != Allowance::Unknown {
            return;
        }
        if let Err(reason) = self.probe().await {
            tracing::warn!(reason, "the plan's usage can't be read from an answer either");
        }
        if self.allowance() == Allowance::Unknown {
            *self.last_failure.lock().unwrap_or_else(PoisonError::into_inner) = Some(now);
        }
    }

    fn is_due(&self, now: i64) -> bool {
        let last_failure = *self.last_failure.lock().unwrap_or_else(PoisonError::into_inner);
        if last_failure.is_some_and(|failed_at| now - failed_at < FAILED_READING_PAUSE) {
            return false;
        }
        let max_age = if self.resume_time().is_some() {
            PAUSED_RECHECK_AGE
        } else {
            READING_REFRESH_AGE.min(READING_MAX_AGE)
        };
        let usage = self.lock();
        if usage.no_windows_read_at.is_some_and(|read_at| now - read_at <= max_age) {
            return false;
        }

        [usage.five_hour, usage.weekly]
            .iter()
            .any(|window| window.is_none_or(|window| !window.is_current(now, max_age)))
    }

    /// Has Claude say one word, since each answer comes with both windows, even one that has only just
    /// started.
    async fn probe(&self) -> Result<(), String> {
        tokio::time::timeout(LIMITS_TIMEOUT, self.ask_for_one_word())
            .await
            .map_err(|_| "Claude didn't answer in time".to_owned())?
            .map_err(|error| error.to_string())
    }

    async fn ask_for_one_word(&self) -> Result<(), ClaudeError> {
        let options = ClaudeSessionOptions {
            cwd: self.workspace_root.to_path_buf(),
            environment: self.agent_environment.as_ref().clone(),
            model: Some(PROBE_MODEL.to_owned()),
            tools: Some(Vec::new()),
            system_prompt: Some(PROBE_PROMPT.to_owned()),
            max_turns: Some(1),
            is_one_off: true,
            ..ClaudeSessionOptions::default()
        };
        let mut connection = self.claude.start(options, Arc::new(OneOffHost)).await?;
        connection.session.send_prompt(user_message(PROBE_PROMPT, &[]))?;
        while let Some(received) = connection.messages.recv().await {
            match received?.message {
                ClaudeMessage::RateLimitEvent(event) => self.note_event(&event.rate_limit_info),
                ClaudeMessage::Result(_) => break,
                _ => {}
            }
        }

        Ok(())
    }

    fn lock(&self) -> MutexGuard<'_, UsageState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
