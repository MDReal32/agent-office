use std::sync::{Mutex, PoisonError};

use super::constants::{IDEAS_FORUM, REVIEW_EVERY};
use super::review_posts::review_posts;
use super::show_idea::show_idea;
use crate::work::discord::discord_api::DiscordApi;
use crate::work::discord::send_error::SendError;
use crate::work::discord::server::constants::SERVER_PLACES;
use crate::work::discord::server::server_places::ServerPlaces;
use crate::work::flow::work_tools::WorkTools;

/// Keeps the ideas' posts as the office has the ideas.
#[derive(Debug, Default)]
pub struct IdeaBoard {
    reviewed_at: Mutex<Option<i64>>,
}

impl IdeaBoard {
    /// Has every open post looked at anew, after a time in which Discord told of nothing.
    pub fn ask_for_review(&self) {
        self.set_reviewed(None);
    }

    /// Shows everything that isn't there yet, and reviews the open posts when that is due. One idea that
    /// can't be shown doesn't hold up the others.
    pub async fn show(&self, tools: &WorkTools, api: &DiscordApi) -> Result<(), SendError> {
        let places: ServerPlaces = tools.store.value(SERVER_PLACES)?.unwrap_or_default();
        let Some(forum_id) = places
            .ideas_channel
            .filter(|_| places.server_id == api.settings.server_id)
        else {
            return Ok(());
        };
        let known: Option<String> = tools.store.value(IDEAS_FORUM)?;
        if known.as_ref() != Some(&forum_id) {
            if known.is_some() {
                tools.ideas.forget_posts()?;
            }
            tools.store.set_value(IDEAS_FORUM, &forum_id)?;
        }
        let mut refusal = None;
        for idea in tools.ideas.store.ideas()? {
            if idea.is_closed {
                continue;
            }
            match show_idea(tools, api, &forum_id, &idea).await {
                Ok(()) => {}
                Err(SendError::Gone) => tools.ideas.drop_post(idea.id)?,
                Err(SendError::Refused(reason)) => {
                    tracing::warn!(reason, idea = idea.id, "an idea can't be shown in Discord");
                    refusal = Some(SendError::Refused(reason));
                }
                Err(error) => return Err(error),
            }
        }
        let now = tools.clock.now();
        if self.is_review_due(now) {
            self.set_reviewed(Some(now));
            if let Err(error) = review_posts(tools, api).await {
                self.set_reviewed(None);
                return Err(error);
            }
        }

        refusal.map_or(Ok(()), Err)
    }

    fn is_review_due(&self, now: i64) -> bool {
        self.reviewed_at
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_none_or(|reviewed| now - reviewed >= REVIEW_EVERY)
    }

    fn set_reviewed(&self, at: Option<i64>) {
        *self.reviewed_at.lock().unwrap_or_else(PoisonError::into_inner) = at;
    }
}
