use std::sync::{Arc, Mutex, PoisonError};

use super::constants::{LOOK_EVERY, REPLACE_PATIENCE};
use super::hand_over::hand_over;
use super::remove_old_versions::remove_old_versions;
use super::update_service::UpdateService;
use crate::connect::home_requests::HomeRequests;
use crate::session::constants::ANSWER_PATIENCE;
use crate::session::coordinator_turns::CoordinatorTurns;
use crate::workspace::office_layout::OfficeLayout;

/// Looks for a newer version of the office for as long as it runs, and has it take this one's place. An
/// agent at work goes on where it was after the restart; only an answer under way and a repository
/// that is being connected or taken out are waited for.
pub async fn keep_office_new(
    updates: Arc<UpdateService>,
    layout: Arc<OfficeLayout>,
    turns: Arc<CoordinatorTurns>,
    requests: Option<Arc<Mutex<HomeRequests>>>,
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
                while is_changing_repositories(requests.as_deref()) {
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

fn is_changing_repositories(requests: Option<&Mutex<HomeRequests>>) -> bool {
    requests.is_some_and(|requests| requests.lock().unwrap_or_else(PoisonError::into_inner).is_under_way())
}
