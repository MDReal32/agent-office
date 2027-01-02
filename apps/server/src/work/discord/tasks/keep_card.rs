use super::constants::CARD_BOOK;
use super::read_cards::read_cards;
use super::task_card::TaskCard;
use crate::work::store::work_store_service::WorkStoreService;

/// Remembers a feature's message, or with None that it gets no other one.
pub fn keep_card(
    store: &WorkStoreService,
    server_id: &str,
    feature_id: i64,
    card: Option<TaskCard>,
) -> rusqlite::Result<()> {
    let mut book = read_cards(store, server_id)?;
    book.cards.insert(feature_id, card);

    store.set_value(CARD_BOOK, &book)
}
