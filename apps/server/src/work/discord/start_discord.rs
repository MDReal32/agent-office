use std::sync::Arc;

use super::constants::{DISCORD_API, TOKEN_VARIABLE};
use super::discord_messenger::DiscordMessenger;
use super::discord_settings::DiscordSettings;
use crate::work::messages::attend_messenger::attend_messenger;
use crate::work::service::work_service::WorkService;

/// Talks with the owner over Discord for as long as the office runs, when there is a bot for it.
pub async fn start_discord(work: Arc<WorkService>) {
    let Some(settings) = DiscordSettings::read(&work.tools.secrets).await else {
        tracing::info!("no Discord bot: set {TOKEN_VARIABLE} to talk with the office there");
        return;
    };
    let messenger = DiscordMessenger::new(work.tools.http.clone(), DISCORD_API, settings);

    attend_messenger(work, Arc::new(messenger)).await;
}
