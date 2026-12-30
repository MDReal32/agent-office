use std::sync::Arc;

use super::constants::{ANSWER_PATIENCE, LOOK_EVERY, REPLACE_PATIENCE};
use super::hand_over::hand_over;
use super::remove_old_versions::remove_old_versions;
use super::update_service::UpdateService;
use crate::connect::connection_state::ConnectionState;
use crate::connect::repository_connector_service::RepositoryConnectorService;
use crate::session::coordinator_turns::CoordinatorTurns;
use crate::workspace::office_layout::OfficeLayout;

/// Looks for a newer version of the office for as long as it runs, and has it take this one's place. An
/// agent at work goes on where it was after the restart; only an answer under way and a repository
/// that is being connected are waited for.
pub async fn keep_office_new(
    updates: Arc<UpdateService>,
    layout: Arc<OfficeLayout>,
    turns: Arc<CoordinatorTurns>,
    connector: Option<Arc<RepositoryConnectorService>>,
    on_network: bool,
) {
    loop {
        match updates.look().await {
            Ok(Some(update)) => {
                if tokio::time::timeout(ANSWER_PATIENCE, turns.wait_until_free())
                    .await
                    .is_err()
                {
                    tracing::info!("the coordinator still answers, so the update doesn't wait any longer");
                }
                while is_connecting(connector.as_deref()) {
                    tokio::time::sleep(LOOK_EVERY).await;
                }
                tracing::info!(commit = update.commit, "a newer version takes this office's place");
                match hand_over(&layout, &update, on_network) {
                    Ok(()) => tokio::time::sleep(REPLACE_PATIENCE).await,
                    Err(error) => tracing::error!(%error, "the newer version can't take this office's place"),
                }
            }
            Ok(None) => remove_old_versions(&updates),
            Err(error) => tracing::warn!(%error, "couldn't look for a newer version of the office"),
        }
        tokio::time::sleep(LOOK_EVERY).await;
    }
}

fn is_connecting(connector: Option<&RepositoryConnectorService>) -> bool {
    connector
        .and_then(RepositoryConnectorService::connection)
        .is_some_and(|connection| connection.state == ConnectionState::Connecting)
}
