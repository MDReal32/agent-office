use std::sync::Arc;

use super::constants::DISCORD_API;
use super::coordinator_bot::CoordinatorBot;
use super::manager_bot::ManagerBot;
use crate::settings::discord_settings::DiscordSettings;
use crate::work::service::work_service::WorkService;

/// Runs both bots for as long as the office runs, when setup was given them.
pub async fn start_discord(work: Arc<WorkService>, settings: Option<DiscordSettings>) {
    let Some(settings) = settings else {
        tracing::info!("no Discord: run `agent-office setup` to talk with the office there");
        return;
    };
    let http = &work.tools.http;
    let manager = ManagerBot::new(http.clone(), DISCORD_API, &settings);
    let coordinator = CoordinatorBot::new(http.clone(), DISCORD_API, settings);

    tokio::join!(coordinator.run(&work), manager.run(&work));
}
