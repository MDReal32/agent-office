use std::sync::Arc;

use super::office_state::OfficeState;
use crate::update::keep_office_new::keep_office_new;
use crate::update::settle_update::settle_update;
use crate::update::update_service::UpdateService;

/// Tells the owner of the update this office opened after, and looks for the next ones.
pub fn start_updates(state: &OfficeState, updates: &Arc<UpdateService>) {
    let settled = settle_update(
        &updates.tools,
        &state.layout.run_directory,
        updates.running.as_deref(),
        &updates.config.project,
    );
    if let Err(error) = settled {
        tracing::error!(%error, "how the last update went can't be told");
    }
    tokio::spawn(keep_office_new(
        updates.clone(),
        state.layout.clone(),
        state.pm.turns.clone(),
        state.connector.as_ref().map(|connector| connector.requests.clone()),
        !state.settings.network_urls.is_empty(),
    ));
}
