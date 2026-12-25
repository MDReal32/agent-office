use std::time::Instant;

use super::connection_end::ConnectionEnd;
use super::constants::{GOOD_CONNECTION, RECONNECT_WAIT, RECONNECT_WAIT_LIMIT, RESUME_TRIES};
use super::discord_client::DiscordClient;
use super::gateway_connection::GatewayConnection;
use super::gateway_listener::GatewayListener;
use super::wait_a_little::wait_a_little;

/// Keeps a bot connected, and comes back by itself after every break. It only ends when trying again
/// can't help.
pub async fn stay_connected<L: GatewayListener>(bot: &str, client: &DiscordClient, listener: &L) {
    let mut session = None;
    let mut wait = RECONNECT_WAIT;
    let mut failures = 0;
    loop {
        let started = Instant::now();
        let ended = match GatewayConnection::open(client, listener, &mut session).await {
            Ok(connection) => connection.listen().await,
            Err(error) => Err(error),
        };
        listener.disconnect();
        if started.elapsed() >= GOOD_CONNECTION {
            wait = RECONNECT_WAIT;
            failures = 0;
        }
        failures += 1;
        match ended {
            Ok(ConnectionEnd::Resume) => tracing::info!(bot, "the connection to Discord ended"),
            Ok(ConnectionEnd::StartAnew) => session = None,
            Ok(ConnectionEnd::GiveUp(reason)) => {
                tracing::error!(bot, reason, "the bot stays away until the office starts again");
                return;
            }
            Err(error) => tracing::warn!(bot, error, "Discord can't be reached"),
        }
        if failures >= RESUME_TRIES {
            session = None;
        }
        wait_a_little(wait).await;
        wait = (wait * 2).min(RECONNECT_WAIT_LIMIT);
    }
}
