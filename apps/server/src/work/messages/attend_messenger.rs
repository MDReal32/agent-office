use std::sync::Arc;

use super::constants::{FIRST_MESSAGES, HAD_MESSENGER};
use super::messenger::Messenger;
use super::send_messages::send_messages;
use crate::work::service::work_service::WorkService;

/// Carries messages both ways for as long as the office runs, beside its work, which never waits for it.
pub async fn attend_messenger(work: Arc<WorkService>, messenger: Arc<dyn Messenger>) {
    if let Err(error) = drop_old_messages(&work) {
        tracing::error!(%error, "the messages from before the messenger can't be dropped");
    }

    tokio::join!(messenger.listen(&work), send_messages(&work.tools, messenger.as_ref()));
}

/// The first time there is a messenger, only the newest of what gathered without one is worth sending.
fn drop_old_messages(work: &WorkService) -> rusqlite::Result<()> {
    let store = &work.tools.store;
    if store.value(HAD_MESSENGER)?.unwrap_or(false) {
        return Ok(());
    }
    store.keep_newest_outgoing(FIRST_MESSAGES)?;

    store.set_value(HAD_MESSENGER, &true)
}
