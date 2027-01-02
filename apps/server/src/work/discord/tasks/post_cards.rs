use super::keep_card::keep_card;
use super::read_cards::read_cards;
use super::task_card::TaskCard;
use super::write_card::write_card;
use crate::work::discord::discord_api::DiscordApi;
use crate::work::discord::send_error::SendError;
use crate::work::discord::server::forget_channel::forget_channel;
use crate::work::discord::server::read_places::read_places;
use crate::work::flow::work_tools::WorkTools;
use crate::work::owner::owner_note::OwnerNote;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::feature_state::FeatureState;

/// Gives every task that isn't over a message in its project's channel, without a sound. One whose
/// answer to the owner still has to go there waits, since that answer becomes its message.
pub async fn post_cards(tools: &WorkTools, api: &DiscordApi) -> Result<(), SendError> {
    let (store, server_id) = (&tools.store, &api.settings.server_id);
    if tools.presence.is_being_answered() {
        return Ok(());
    }
    let places = read_places(store, server_id)?;
    let book = read_cards(store, server_id)?;
    let (notes, tasks) = (store.notes()?, store.tasks()?);
    for feature in store.features()? {
        let is_over = matches!(feature.state, FeatureState::Shipped | FeatureState::Cancelled);
        if is_over || book.cards.contains_key(&feature.id) || is_about_to_be_told(&notes, &feature) {
            continue;
        }
        let Some(channel_id) = places.channel_of_project(&feature.project) else {
            continue;
        };
        let text = write_card(None, &feature, &tasks);
        let card = match api
            .send_text(channel_id, &text, &format!("task-{}", feature.id), true)
            .await
        {
            Ok(message_id) => Some(TaskCard {
                channel_id: channel_id.to_owned(),
                message_id,
                answer: None,
                shown: text,
                edited_at: tools.clock.now(),
            }),
            Err(SendError::Gone) => return Ok(forget_channel(store, server_id, channel_id)?),
            Err(SendError::Refused(reason)) => {
                tracing::warn!(reason, feature = feature.id, "a task can't be shown in Discord");
                None
            }
            Err(error) => return Err(error),
        };
        keep_card(store, server_id, feature.id, card)?;
        tools.talk.spoken.notify_one();
    }

    Ok(())
}

fn is_about_to_be_told(notes: &[OwnerNote], feature: &Feature) -> bool {
    notes
        .iter()
        .any(|note| note.place.project() == Some(&feature.project) && note.feature_ids.contains(&feature.id))
}
