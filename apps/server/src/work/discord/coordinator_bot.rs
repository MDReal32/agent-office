use std::time::Instant;

use tokio::sync::OnceCell;

use super::connection_end::ConnectionEnd;
use super::constants::{GOOD_CONNECTION, RECONNECT_WAIT, RECONNECT_WAIT_LIMIT, RESUME_TRIES};
use super::discord_api::DiscordApi;
use super::discord_link::DiscordLink;
use super::discord_settings::DiscordSettings;
use super::gateway_connection::GatewayConnection;
use super::send_notes::send_notes;
use super::wait_a_little::wait_a_little;
use crate::work::service::work_service::WorkService;

/// The bot through which the owner and the office talk in direct messages, and nobody else does.
#[derive(Debug)]
pub struct CoordinatorBot {
    api: DiscordApi,
    link: DiscordLink,
}

impl CoordinatorBot {
    pub fn new(http: reqwest::Client, address: &str, settings: DiscordSettings) -> Self {
        Self {
            api: DiscordApi {
                http,
                address: address.to_owned(),
                settings,
                direct_channel: OnceCell::new(),
            },
            link: DiscordLink::default(),
        }
    }

    /// Carries messages both ways for as long as the office runs, beside its work, which never waits
    /// for it.
    pub async fn run(&self, work: &WorkService) {
        tokio::join!(
            self.stay_connected(work),
            send_notes(&work.tools, &self.api, &self.link)
        );
    }

    /// Comes back by itself after every break. It only ends when trying again can't help.
    async fn stay_connected(&self, work: &WorkService) {
        let mut session = None;
        let mut wait = RECONNECT_WAIT;
        let mut failures = 0;
        loop {
            let started = Instant::now();
            let ended = match GatewayConnection::open(work, &self.api, &self.link, &mut session).await {
                Ok(connection) => connection.listen().await,
                Err(error) => Err(error),
            };
            self.link.disconnect(work.tools.clock.now());
            if started.elapsed() >= GOOD_CONNECTION {
                wait = RECONNECT_WAIT;
                failures = 0;
            }
            failures += 1;
            match ended {
                Ok(ConnectionEnd::Resume) => tracing::info!("the connection to Discord ended"),
                Ok(ConnectionEnd::StartAnew) => session = None,
                Ok(ConnectionEnd::GiveUp(reason)) => {
                    tracing::error!(reason, "the bot hears nobody until the office starts again");
                    return;
                }
                Err(error) => tracing::warn!(error, "Discord can't be reached"),
            }
            if failures >= RESUME_TRIES {
                session = None;
            }
            wait_a_little(wait).await;
            wait = (wait * 2).min(RECONNECT_WAIT_LIMIT);
        }
    }
}
