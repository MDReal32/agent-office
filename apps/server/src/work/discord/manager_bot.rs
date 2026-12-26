use super::discord_client::DiscordClient;
use super::manager_listener::ManagerListener;
use super::server::keep_server::keep_server;
use super::stay_connected::stay_connected;
use super::threads::show_threads::show_threads;
use crate::settings::discord_settings::DiscordSettings;
use crate::work::flow::work_tools::WorkTools;
use crate::work::service::work_service::WorkService;

/// The silent bot that keeps the owner's server as the office needs it and shows the agents' threads
/// there.
#[derive(Debug)]
pub struct ManagerBot {
    client: DiscordClient,
    server_id: String,
}

impl ManagerBot {
    pub fn new(http: reqwest::Client, address: &str, settings: &DiscordSettings) -> Self {
        Self {
            client: DiscordClient::new(http, address, &settings.manager_token),
            server_id: settings.server_id.clone(),
        }
    }

    pub async fn run(&self, work: &WorkService) {
        tokio::join!(
            stay_connected("manager", &self.client, &ManagerListener),
            self.tend_server(&work.tools)
        );
    }

    async fn tend_server(&self, tools: &WorkTools) {
        let places = keep_server(tools, &self.client, &self.server_id).await;

        show_threads(tools, &self.client, &places).await;
    }
}
