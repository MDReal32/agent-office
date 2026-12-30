use super::clean_request::CleanRequest;
use super::constants::CLEAN_REQUEST;
use crate::work::flow::work_tools::WorkTools;
use crate::work::owner::owner_note::OwnerNote;

/// Tells the owner what came of their wish for a clean of the server, where they asked, and puts the
/// wish away, which happens only once they were told.
pub fn answer_clean_request(tools: &WorkTools, request: CleanRequest, text: impl Into<String>) {
    tools.tell_owner(OwnerNote {
        place: request.place,
        ..OwnerNote::reply(text)
    });
    if let Err(error) = tools.store.set_value(CLEAN_REQUEST, &None::<CleanRequest>) {
        tracing::error!(%error, "an answered wish for a clean of the Discord server can't be put away");
    }
}
