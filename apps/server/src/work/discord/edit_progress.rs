use super::discord_api::DiscordApi;
use super::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;
use crate::work::owner::constants::{PROGRESS_MESSAGES, PROGRESS_WAIT};
use crate::work::owner::progress_message::ProgressMessage;
use crate::work::owner::write_progress::write_progress;
use crate::work::tasks::feature_state::FeatureState;

/// Writes how far the owner's tasks are into the messages that took them on. An edit makes no sound,
/// so it is no new message to them. A message is left alone once its tasks are over or it was deleted.
pub async fn edit_progress(tools: &WorkTools, api: &DiscordApi) -> Result<(), SendError> {
    let store = &tools.store;
    let messages: Vec<ProgressMessage> = store.value(PROGRESS_MESSAGES)?.unwrap_or_default();
    if messages.is_empty() {
        return Ok(());
    }
    let now = tools.clock.now();
    let (features, tasks) = (store.features()?, store.tasks()?);
    let mut kept = messages.clone();
    for message in &messages {
        let text = write_progress(message, &features, &tasks);
        let is_over = !features.iter().any(|feature| {
            message.feature_ids.contains(&feature.id)
                && !matches!(feature.state, FeatureState::Shipped | FeatureState::Cancelled)
        });
        let is_new = text != message.shown;
        if is_new && now - message.edited_at < PROGRESS_WAIT {
            continue;
        }
        let is_gone = is_new && !edit(api, &message.message_id, &text).await?;
        if is_over || is_gone {
            kept.retain(|other| other.message_id != message.message_id);
        } else if let Some(edited) = kept
            .iter_mut()
            .find(|other| is_new && other.message_id == message.message_id)
        {
            edited.shown = text;
            edited.edited_at = now;
        }
        if kept != messages {
            store.set_value(PROGRESS_MESSAGES, &kept)?;
        }
    }

    Ok(())
}

/// Whether the message is still there.
async fn edit(api: &DiscordApi, message_id: &str, text: &str) -> Result<bool, SendError> {
    let channel_id = api.direct_channel().await?;
    match api.edit(channel_id, message_id, text).await {
        Ok(()) => Ok(true),
        Err(SendError::Gone) => Ok(false),
        Err(SendError::Refused(reason)) => {
            tracing::warn!(reason, "a task's progress can't be shown");
            Ok(false)
        }
        Err(error) => Err(error),
    }
}
