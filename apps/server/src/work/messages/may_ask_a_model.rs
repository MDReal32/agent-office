use super::constants::KEPT_MESSAGE;
use super::name_message::name_message;
use super::quote_messages::quote_messages;
use crate::work::owner::owner_note::OwnerNote;
use crate::work::service::describe_time::describe_time;
use crate::work::service::work_service::WorkService;
use crate::work::store::incoming_message::IncomingMessage;

/// Whether the plan's limits let a model think about `messages` now. When they don't, the owner hears
/// once that these wait.
pub async fn may_ask_a_model(work: &WorkService, messages: &[IncomingMessage]) -> rusqlite::Result<bool> {
    let tools = &work.tools;
    tools.usage.refresh().await;
    if tools.usage.allowance().may_start() {
        return Ok(true);
    }
    let last_kept: i64 = tools.store.value(KEPT_MESSAGE)?.unwrap_or_default();
    let new: Vec<IncomingMessage> = messages
        .iter()
        .filter(|message| message.id > last_kept)
        .cloned()
        .collect();
    if let Some(last) = new.last() {
        tools.store.set_value(KEPT_MESSAGE, &last.id)?;
        let when = tools.usage.resume_time().map_or_else(
            || "as soon as it's free again".to_owned(),
            |time| describe_time(time, &tools.company_time()),
        );
        tools.tell_owner(OwnerNote {
            quote: quote_messages(&new),
            ..OwnerNote::reply(format!(
                "I have to think about {}, and our Claude limit is used up for now. I'll answer {when}. “status”, “pause” and “project: what you want” work right away.",
                name_message(last)
            ))
        });
    }

    Ok(false)
}
