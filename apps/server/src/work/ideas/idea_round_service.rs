use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::task::JoinHandle;

use super::answer_comment::answer_comment;
use super::idea::Idea;
use super::settle_idea::settle_idea;
use crate::work::flow::work_tools::WorkTools;

/// Does what the owner's verdicts on the ideas ask for, and has their comments answered, each one at a
/// time.
#[derive(Debug, Default)]
pub struct IdeaRoundService {
    settling: Mutex<Option<JoinHandle<()>>>,
    answering: Mutex<Option<JoinHandle<()>>>,
}

impl IdeaRoundService {
    pub fn is_speaking(&self) -> bool {
        is_busy(&self.answering)
    }

    /// Breaks off the answer under way, which is started again later.
    pub fn stop(&self) {
        if let Some(answering) = lock(&self.answering).take() {
            answering.abort();
        }
    }

    /// Whether a comment of the owner's waits, who isn't writing on.
    pub fn has_open_comment(&self, tools: &WorkTools) -> rusqlite::Result<bool> {
        Ok(find_commented(tools)?.is_some())
    }

    /// Looks once what there is to do. A verdict asks no model, so it is gone by even while the plan's
    /// limits let nobody speak.
    pub fn look(&self, tools: &Arc<WorkTools>, may_speak: bool) -> rusqlite::Result<()> {
        if !is_busy(&self.settling) {
            let now = tools.clock.now();
            let mut ideas = tools.ideas.store.ideas()?;
            ideas.retain(|idea| idea.needs_settling() && idea.retry_at <= now);
            if let Some(idea) = ideas.into_iter().next() {
                let tools = tools.clone();
                *lock(&self.settling) = Some(tokio::spawn(async move {
                    let settled = settle_idea(&tools, &idea).await.map_err(|error| error.to_string());
                    note_end(&tools, &idea, settled);
                }));
            }
        }
        if !may_speak || self.is_speaking() {
            return Ok(());
        }
        if let Some(idea) = find_commented(tools)? {
            let tools = tools.clone();
            *lock(&self.answering) = Some(tokio::spawn(async move {
                let answered = answer_comment(&tools, &idea).await;
                note_end(&tools, &idea, answered);
            }));
        }

        Ok(())
    }
}

/// The first idea with a comment to answer, once the owner has stopped writing under it.
fn find_commented(tools: &WorkTools) -> rusqlite::Result<Option<Idea>> {
    let now = tools.clock.now();
    let patience = tools.config.owner_chat.wait_for_more_seconds;
    let mut ideas = tools.ideas.store.ideas()?;
    ideas.retain(|idea| {
        let last = idea.words.iter().map(|word| word.created_at).max().unwrap_or_default();

        idea.has_open_comment() && idea.retry_at <= now && last + patience <= now
    });

    Ok(ideas.into_iter().next())
}

fn note_end(tools: &WorkTools, idea: &Idea, end: Result<(), String>) {
    let Err(reason) = end else {
        return;
    };
    tracing::warn!(reason, idea = idea.id, "an idea can't be gone on with yet");
    if let Err(error) = tools.ideas.put_off(idea.id) {
        tracing::error!(%error, "an idea can't be kept");
    }
}

fn is_busy(work: &Mutex<Option<JoinHandle<()>>>) -> bool {
    lock(work).as_ref().is_some_and(|work| !work.is_finished())
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
