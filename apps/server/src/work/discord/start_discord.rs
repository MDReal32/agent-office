use std::sync::Arc;

use super::constants::DISCORD_API;
use super::coordinator_bot::CoordinatorBot;
use crate::settings::discord_settings::DiscordSettings;
use crate::work::service::work_service::WorkService;

/// Runs the bot for as long as the office runs, when setup was given one.
pub async fn start_discord(work: Arc<WorkService>, settings: Option<DiscordSettings>) {
    let Some(settings) = settings else {
        tracing::info!("no Discord: run `agent-office setup` to talk with the office there");
        return;
    };
    let http = work.tools.http.clone();

    CoordinatorBot::new(http, DISCORD_API, settings).run(&work).await;
}
