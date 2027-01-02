use super::card_book::CardBook;
use super::constants::{CARD_BOOK, EDIT_WAIT};
use super::read_cards::read_cards;
use super::task_card::TaskCard;
use super::write_card::write_card;
use crate::work::discord::discord_api::DiscordApi;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;
use crate::work::tasks::feature_state::FeatureState;

/// Writes how far the tasks are into their messages. An edit makes no sound, so it is no new message to
/// the owner. A message is left alone once its task is over or it was deleted.
pub async fn edit_cards(tools: &WorkTools, api: &DiscordApi) -> Result<(), SendError> {
    let store = &tools.store;
    let mut book: CardBook = read_cards(store, &api.settings.server_id)?;
    let (features, tasks) = (store.features()?, store.tasks()?);
    let now = tools.clock.now();
    for (feature_id, card) in book.cards.clone() {
        let feature = features.iter().find(|feature| feature.id == feature_id);
        let is_over =
            feature.is_none_or(|feature| matches!(feature.state, FeatureState::Shipped | FeatureState::Cancelled));
        let mut kept = card.clone();
        if let (Some(feature), Some(card)) = (feature, &card) {
            let text = write_card(card.answer.as_deref(), feature, &tasks);
            if text != card.shown {
                if now - card.edited_at < EDIT_WAIT {
                    continue;
                }
                kept = edit(api, card, &text).await?.then(|| TaskCard {
                    shown: text,
                    edited_at: now,
                    ..card.clone()
                });
            }
        }
        if is_over {
            book.cards.shift_remove(&feature_id);
        } else if kept != card {
            book.cards.insert(feature_id, kept);
        } else {
            continue;
        }
        store.set_value(CARD_BOOK, &book)?;
    }

    Ok(())
}

/// Whether the message is still there.
async fn edit(api: &DiscordApi, card: &TaskCard, text: &str) -> Result<bool, SendError> {
    match api.edit(&card.channel_id, &card.message_id, text).await {
        Ok(()) => Ok(true),
        Err(SendError::Gone) => Ok(false),
        Err(SendError::Refused(reason)) => {
            tracing::warn!(reason, "a task's progress can't be shown");
            Ok(false)
        }
        Err(error) => Err(error),
    }
}
