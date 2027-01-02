use super::card_book::CardBook;
use super::constants::CARD_BOOK;
use crate::work::store::work_store_service::WorkStoreService;

/// The tasks' messages in this server. Another server starts without any.
pub fn read_cards(store: &WorkStoreService, server_id: &str) -> rusqlite::Result<CardBook> {
    let known: Option<CardBook> = store.value(CARD_BOOK)?;

    Ok(known
        .filter(|book| book.server_id == server_id)
        .unwrap_or_else(|| CardBook {
            server_id: server_id.to_owned(),
            ..CardBook::default()
        }))
}
