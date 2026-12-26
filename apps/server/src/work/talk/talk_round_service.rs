use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::task::JoinHandle;

use super::choose_turn::choose_turn;
use super::take_turn::take_turn;
use super::watch_silence::watch_silence;
use crate::work::flow::work_tools::WorkTools;

/// Gives the colleagues their turns in the threads, one at a time, and minds the questions nobody
/// answers.
#[derive(Debug, Default)]
pub struct TalkRoundService {
    speaking: Mutex<Option<JoinHandle<()>>>,
    /// When the silence was last measured. An office that was off counts none of that time.
    last_look: Mutex<Option<i64>>,
}

impl TalkRoundService {
    pub fn is_speaking(&self) -> bool {
        lock(&self.speaking)
            .as_ref()
            .is_some_and(|speaking| !speaking.is_finished())
    }

    /// Breaks off who is speaking, whose turn comes again.
    pub fn stop(&self) {
        if let Some(speaking) = lock(&self.speaking).take() {
            speaking.abort();
        }
    }

    /// Looks once whose turn it is. Nobody's silence counts while the office may not speak, or while
    /// somebody still has to have its turn.
    pub fn look(&self, tools: &Arc<WorkTools>, may_speak: bool) -> rusqlite::Result<()> {
        let now = tools.clock.now();
        let before = lock(&self.last_look).replace(now);
        if self.is_speaking() {
            return Ok(());
        }
        if let Some(turn) = choose_turn(tools)? {
            if may_speak {
                let tools = tools.clone();
                *lock(&self.speaking) = Some(tokio::spawn(async move {
                    match take_turn(&tools, &turn).await {
                        Ok(()) => tools.talk.moved.notify_one(),
                        Err(reason) => {
                            tracing::warn!(reason, speaker = turn.speaker.name(), "a colleague couldn't answer");
                        }
                    }
                }));
            }
            return Ok(());
        }
        if !may_speak {
            return Ok(());
        }

        watch_silence(tools, before.map_or(0, |before| (now - before).max(0)))
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
