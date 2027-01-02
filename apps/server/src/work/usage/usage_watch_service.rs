use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::Value;

use super::allowance::Allowance;
use super::apply_chosen_stop::apply_chosen_stop;
use super::chosen_stop::ChosenStop;
use super::chosen_stops::ChosenStops;
use super::constants::{
    CHOSEN_STOPS, FAILED_READING_PAUSE, FULL_HOURS, HIGHEST_STOP, NEW_JOBS_MARGIN, PAUSED_RECHECK_AGE, READING_MAX_AGE,
    READING_REFRESH_AGE, UNKNOWN_LIMIT_PAUSE,
};
use super::decide_allowance::decide_allowance;
use super::find_resume_time::find_resume_time;
use super::full_hours::FullHours;
use super::limit_window::LimitWindow;
use super::note_plan_limits::note_plan_limits;
use super::note_rate_limit_event::note_rate_limit_event;
use super::stop_choice::StopChoice;
use super::usage_state::UsageState;
use super::window_thresholds::WindowThresholds;
use crate::claude::claude_starter::ClaudeStarter;
use crate::limits::ask_for_one_word::ask_for_one_word;
use crate::limits::constants::LIMITS_TIMEOUT;
use crate::limits::limits_service::LimitsService;
use crate::settings::environment::Environment;
use crate::work::clock::Clock;
use crate::work::store::work_store_service::WorkStoreService;
use crate::workspace::usage_thresholds::UsageThresholds;

/// Watches the plan's usage for the work the office does by itself: from what every session says as
/// it works, and by asking when that is too old.
#[derive(Debug)]
pub struct UsageWatchService {
    /// What counts for a window the owner chose no stop for.
    pub thresholds: UsageThresholds,
    pub store: WorkStoreService,
    pub chosen: Mutex<ChosenStops>,
    pub full_hours: Mutex<FullHours>,
    pub time_zone: String,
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
        self.limits.note_event(info);
        note_rate_limit_event(&mut self.lock(), info, self.clock.now());
        self.note_resets();
    }

    /// Claude refused to go on, on the backup model too, whatever the windows say.
    pub fn note_limit_hit(&self) {
        let now = self.clock.now();
        self.lock().limited_until = Some(now + UNKNOWN_LIMIT_PAUSE);
    }

    pub fn allowance(&self) -> Allowance {
        decide_allowance(&self.lock(), self.clock.now(), self.window_thresholds())
    }

    /// When what was begun may go on, None when it may now.
    pub fn resume_time(&self) -> Option<i64> {
        self.find_resume_time(0)
    }

    /// When something new may be begun, None when it may now.
    pub fn new_jobs_time(&self) -> Option<i64> {
        self.find_resume_time(NEW_JOBS_MARGIN)
    }

    fn find_resume_time(&self, margin: u8) -> Option<i64> {
        let full_hours_from = self
            .full_hours()
            .next_start(&self.local_time())
            .map(|start| start.as_second());

        find_resume_time(
            &self.lock(),
            self.clock.now(),
            self.window_thresholds(),
            full_hours_from,
            margin,
        )
    }

    /// What counts for each window now: what the owner set, but for the hours in which the five-hour one may be
    /// used up.
    pub fn window_thresholds(&self) -> WindowThresholds {
        let mut thresholds = self.set_thresholds();
        if self.are_full_hours_on() {
            thresholds.five_hour = apply_chosen_stop(self.thresholds, HIGHEST_STOP);
        }

        thresholds
    }

    /// What the owner set for each window, the hours of full use aside.
    pub fn set_thresholds(&self) -> WindowThresholds {
        WindowThresholds::at(self.clock.now(), self.thresholds, &self.chosen_stops())
    }

    pub fn full_hours(&self) -> FullHours {
        self.full_hours.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    pub fn are_full_hours_on(&self) -> bool {
        self.full_hours().are_on(&self.local_time())
    }

    pub fn set_full_hours(&self, hours: FullHours) -> rusqlite::Result<()> {
        let mut current = self.full_hours.lock().unwrap_or_else(PoisonError::into_inner);
        self.store.set_value(FULL_HOURS, &hours)?;
        *current = hours;

        Ok(())
    }

    fn local_time(&self) -> jiff::ZonedDateTime {
        let time_zone = jiff::tz::TimeZone::get(&self.time_zone).unwrap_or(jiff::tz::TimeZone::UTC);
        let now = jiff::Timestamp::from_second(self.clock.now()).unwrap_or(jiff::Timestamp::UNIX_EPOCH);

        now.to_zoned_datetime(time_zone)
    }

    /// The stops the owner chose that still hold.
    pub fn chosen_stops(&self) -> ChosenStops {
        let now = self.clock.now();
        let chosen = *self.chosen.lock().unwrap_or_else(PoisonError::into_inner);

        ChosenStops {
            five_hour: chosen.five_hour.filter(|stop| stop.holds(now)),
            weekly: chosen.weekly.filter(|stop| stop.holds(now)),
        }
    }

    /// Has the office stop where the owner says in `window`, or where it usually does without a choice.
    pub fn choose_stop(&self, window: LimitWindow, choice: Option<StopChoice>) -> rusqlite::Result<()> {
        let resets_at = self.lock().next_reset(window, self.clock.now());
        let stop = choice.map(|choice| ChosenStop {
            stop_at: choice.stop_at,
            until: choice.hold.ends_at(&self.local_time(), resets_at),
            hold: Some(choice.hold),
        });
        let mut chosen = self.chosen.lock().unwrap_or_else(PoisonError::into_inner);
        let mut changed = *chosen;
        changed.set(window, stop);
        self.store.set_value(CHOSEN_STOPS, &changed)?;
        *chosen = changed;

        Ok(())
    }

    /// Gives the stops that wait for a reset nobody knew their end, now that a reading may say it. One
    /// that can't be kept waits for the next reading.
    fn note_resets(&self) {
        let now = self.clock.now();
        let usage = self.usage();
        let mut chosen = self.chosen.lock().unwrap_or_else(PoisonError::into_inner);
        let end =
            |stop: Option<ChosenStop>, window| stop.map(|stop| stop.ending_at_reset(usage.next_reset(window, now)));
        let changed = ChosenStops {
            five_hour: end(chosen.five_hour, LimitWindow::FiveHour),
            weekly: end(chosen.weekly, LimitWindow::Weekly),
        };
        if changed == *chosen {
            return;
        }
        match self.store.set_value(CHOSEN_STOPS, &changed) {
            Ok(()) => *chosen = changed,
            Err(error) => tracing::warn!(%error, "when a chosen stop ends can't be kept yet"),
        }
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
        self.note_resets();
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

    async fn probe(&self) -> Result<(), String> {
        let asked = ask_for_one_word(&self.claude, &self.workspace_root, &self.agent_environment);
        let usage = tokio::time::timeout(LIMITS_TIMEOUT, asked)
            .await
            .map_err(|_| "Claude didn't answer in time".to_owned())?
            .map_err(|error| error.to_string())?;
        if let Some(usage) = usage {
            self.note_event(&usage);
        }

        Ok(())
    }

    fn lock(&self) -> MutexGuard<'_, UsageState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
