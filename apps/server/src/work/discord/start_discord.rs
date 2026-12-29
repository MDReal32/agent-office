use std::path::PathBuf;
use std::sync::Arc;

use super::bot_token::take_token::take_token;
use super::coordinator_bot::CoordinatorBot;
use crate::settings::discord_settings::DiscordSettings;
use crate::work::service::work_service::WorkService;

/// Runs the bot for as long as the office runs, when setup was given one and no other running office on
/// this computer uses it. `home` is the person's home folder, where the offices agree on the bot.
pub async fn start_discord(work: Arc<WorkService>, settings: Option<DiscordSettings>, address: &str, home: PathBuf) {
    let Some(settings) = settings else {
        tracing::info!("no Discord: run `agent-office setup` to talk with the office there");
        return;
    };
    let Some(_lock) = take_token(&work.tools, &home, &settings.coordinator_token) else {
        return;
    };
    let http = work.tools.http.clone();

    CoordinatorBot::new(http, address, settings).run(&work).await;
}
