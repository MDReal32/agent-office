use serde_json::Value;
use tokio::sync::Notify;

use super::catch_up::catch_up;
use super::constants::{
    INTENT_DIRECT_MESSAGE_TYPING, INTENT_DIRECT_MESSAGES, INTENT_SERVER_MESSAGES, INTENT_SERVER_TYPING,
};
use super::discord_api::DiscordApi;
use super::discord_link::DiscordLink;
use super::discord_message::DiscordMessage;
use super::gateway_listener::GatewayListener;
use super::ideas::idea_board::IdeaBoard;
use super::ideas::take_click::take_click;
use super::take_message::take_message;
use super::take_typing::take_typing;
use super::threads::catch_up_with_threads::catch_up_with_threads;
use super::threads::take_word::take_word;
use crate::work::service::work_service::WorkService;

/// Hands the office what the owner writes to the coordinator's bot.
#[derive(Clone, Copy)]
pub struct CoordinatorListener<'a> {
    pub work: &'a WorkService,
    pub api: &'a DiscordApi,
    pub link: &'a DiscordLink,
    /// Wakes whoever goes by the owner's words in the server.
    pub heard: &'a Notify,
    pub board: &'a IdeaBoard,
}

impl CoordinatorListener<'_> {
    async fn take_any_message(&self, message: &DiscordMessage) -> rusqlite::Result<()> {
        if message.is_direct() {
            return take_message(self.work, self.api, message).await;
        }
        if take_word(&self.work.tools, &self.api.settings, message)? {
            self.heard.notify_one();
        }

        Ok(())
    }
}

impl GatewayListener for CoordinatorListener<'_> {
    fn intents(&self) -> u64 {
        INTENT_SERVER_MESSAGES | INTENT_SERVER_TYPING | INTENT_DIRECT_MESSAGES | INTENT_DIRECT_MESSAGE_TYPING
    }

    async fn begin(&self) -> Result<(), String> {
        let caught_up = async {
            catch_up(self.work, self.api).await?;
            catch_up_with_threads(&self.work.tools, self.api).await
        };
        let caught_up = caught_up.await;
        self.heard.notify_one();
        self.board.ask_for_review();
        self.work.tools.ideas.changed.notify_one();

        caught_up.map_err(|error| format!("the messages from before can't be read yet: {error}"))
    }

    fn connect(&self) {
        self.link.connect(self.work.tools.clock.now());
        self.work.tools.outgoing.notify_one();
    }

    fn disconnect(&self) {
        self.link.disconnect(self.work.tools.clock.now());
    }

    async fn take(&self, name: &str, event: Value) -> Result<(), String> {
        match name {
            "TYPING_START" => {
                take_typing(&self.work.tools, &self.api.settings, &event).map_err(|error| error.to_string())?;
            }
            "MESSAGE_CREATE" => match serde_json::from_value::<DiscordMessage>(event) {
                Ok(message) => self
                    .take_any_message(&message)
                    .await
                    .map_err(|error| error.to_string())?,
                Err(error) => tracing::warn!(%error, "a Discord message of an unknown form is skipped"),
            },
            "INTERACTION_CREATE" => {
                take_click(&self.work.tools, self.api, &event)
                    .await
                    .map_err(|error| error.to_string())?;
            }
            _ => {}
        }

        Ok(())
    }
}
