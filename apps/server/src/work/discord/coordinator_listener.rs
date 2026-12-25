use serde_json::Value;

use super::catch_up::catch_up;
use super::constants::{INTENT_DIRECT_MESSAGE_TYPING, INTENT_DIRECT_MESSAGES};
use super::discord_api::DiscordApi;
use super::discord_link::DiscordLink;
use super::discord_message::DiscordMessage;
use super::gateway_listener::GatewayListener;
use super::take_message::take_message;
use super::take_typing::take_typing;
use crate::work::service::work_service::WorkService;

/// Hands the office what the owner writes to the coordinator's bot.
#[derive(Clone, Copy)]
pub struct CoordinatorListener<'a> {
    pub work: &'a WorkService,
    pub api: &'a DiscordApi,
    pub link: &'a DiscordLink,
}

impl GatewayListener for CoordinatorListener<'_> {
    fn intents(&self) -> u64 {
        INTENT_DIRECT_MESSAGES | INTENT_DIRECT_MESSAGE_TYPING
    }

    async fn begin(&self) -> Result<(), String> {
        catch_up(self.work, self.api)
            .await
            .map_err(|error| format!("the messages from before can't be read yet: {error}"))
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
            "TYPING_START" => take_typing(&self.work.tools, &self.api.settings, &event),
            "MESSAGE_CREATE" => match serde_json::from_value::<DiscordMessage>(event) {
                Ok(message) => {
                    take_message(self.work, &self.api.settings, &message).map_err(|error| error.to_string())?;
                }
                Err(error) => tracing::warn!(%error, "a Discord message of an unknown form is skipped"),
            },
            _ => {}
        }

        Ok(())
    }
}
