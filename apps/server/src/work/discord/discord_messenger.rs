use std::time::Instant;

use futures_util::FutureExt;
use futures_util::future::BoxFuture;
use tokio::sync::OnceCell;

use super::connection_end::ConnectionEnd;
use super::constants::{GOOD_CONNECTION, MESSAGE_LIMIT, RECONNECT_WAIT, RECONNECT_WAIT_LIMIT, RESUME_TRIES};
use super::discord_api::DiscordApi;
use super::discord_settings::DiscordSettings;
use super::gateway_connection::GatewayConnection;
use super::split_text::split_text;
use super::wait_a_little::wait_a_little;
use crate::work::messages::messenger::Messenger;
use crate::work::messages::send_error::SendError;
use crate::work::service::work_service::WorkService;
use crate::work::store::outgoing_message::OutgoingMessage;

/// Talks with the owner over a Discord bot.
#[derive(Debug)]
pub struct DiscordMessenger {
    api: DiscordApi,
}

impl DiscordMessenger {
    pub fn new(http: reqwest::Client, address: &str, settings: DiscordSettings) -> Self {
        Self {
            api: DiscordApi {
                http,
                address: address.to_owned(),
                settings,
                direct_channel: OnceCell::new(),
            },
        }
    }

    async fn stay_connected(&self, work: &WorkService) {
        let mut session = None;
        let mut with_content = true;
        let mut wait = RECONNECT_WAIT;
        let mut failures = 0;
        loop {
            let started = Instant::now();
            let ended = match GatewayConnection::open(work, &self.api, &mut session).await {
                Ok(connection) => connection.listen(with_content).await,
                Err(error) => Err(error),
            };
            if started.elapsed() >= GOOD_CONNECTION {
                wait = RECONNECT_WAIT;
                failures = 0;
            }
            failures += 1;
            match ended {
                Ok(ConnectionEnd::Resume) => tracing::info!("the connection to Discord ended"),
                Ok(ConnectionEnd::StartAnew) => session = None,
                Ok(ConnectionEnd::ContentRefused) if with_content && self.api.settings.channel_id.is_some() => {
                    tracing::error!(
                        "Discord doesn't let the bot read the channel: allow it the Message Content intent; until then only direct messages work"
                    );
                    with_content = false;
                    session = None;
                }
                Ok(ConnectionEnd::ContentRefused) => {
                    tracing::error!("the bot hears nobody: Discord refuses what it asks to hear");
                    return;
                }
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

    async fn send_parts(&self, message: &OutgoingMessage) -> Result<(), SendError> {
        let settings = &self.api.settings;
        let channel_id = match &settings.channel_id {
            Some(channel_id) => channel_id,
            None => self.api.direct_channel().await?,
        };
        let text = message.text.replace(&settings.token, "[hidden]");
        for (index, part) in split_text(&text, MESSAGE_LIMIT).iter().enumerate() {
            let nonce = format!("office-{}-{index}", message.id);
            self.api.send(channel_id, &nonce, part).await?;
        }

        Ok(())
    }
}

impl Messenger for DiscordMessenger {
    fn listen<'a>(&'a self, work: &'a WorkService) -> BoxFuture<'a, ()> {
        self.stay_connected(work).boxed()
    }

    fn send<'a>(&'a self, message: &'a OutgoingMessage) -> BoxFuture<'a, Result<(), SendError>> {
        self.send_parts(message).boxed()
    }
}
