use super::choose_notes::choose_notes;
use super::constants::{ATTEMPT_LIFETIME, LAST_NEWS, MESSAGE_LENGTH, SENDING_ATTEMPT};
use super::cut_message::cut_message;
use super::is_quiet_time::is_quiet_time;
use super::owner_message::OwnerMessage;
use super::sending_attempt::SendingAttempt;
use super::sending_moment::SendingMoment;
use super::write_owner_message::write_owner_message;
use crate::work::flow::work_tools::WorkTools;
use crate::work::text::parse_time_of_day::parse_time_of_day;

/// The one message to send now, or None. `connected_since` is when the office could last start telling
/// the owner anything: what is older becomes one summary.
pub fn prepare_message(tools: &WorkTools, connected_since: i64) -> rusqlite::Result<Option<OwnerMessage>> {
    let now = tools.clock.now();
    let store = &tools.store;
    let config = &tools.config.owner_chat;
    let hours = &config.quiet_hours;
    let is_quiet = parse_time_of_day(&hours.from)
        .zip(parse_time_of_day(&hours.to))
        .is_some_and(|(from, to)| is_quiet_time(tools.company_time().time(), from, to));
    let moment = SendingMoment {
        now,
        is_quiet_time: is_quiet,
        is_talking: tools.presence.is_being_answered()
            || !tools.presence.is_quiet(now, config.wait_for_more_seconds)
            || store.has_unanswered()?,
        last_news: store.value(LAST_NEWS)?,
        news_wait: config.news_every_minutes * 60,
    };
    let mut notes = choose_notes(store.notes()?, moment);
    let attempt: Option<SendingAttempt> = store.value(SENDING_ATTEMPT)?.flatten();
    let is_second_try = attempt.is_some_and(|attempt| {
        let is_young = now - attempt.started_at < ATTEMPT_LIFETIME;
        let is_whole = attempt
            .note_ids
            .iter()
            .all(|id| notes.iter().any(|note| note.id == *id));
        if is_young && is_whole {
            notes.retain(|note| attempt.note_ids.contains(&note.id));
        }

        is_young && is_whole
    });
    if notes.is_empty() {
        return Ok(None);
    }
    if !is_second_try {
        let attempt = SendingAttempt {
            note_ids: notes.iter().map(|note| note.id).collect(),
            started_at: now,
        };
        store.set_value(SENDING_ATTEMPT, &attempt)?;
    }
    let was_away = notes.iter().any(|note| note.created_at < connected_since);
    let (text, rest) = cut_message(&write_owner_message(&notes, was_away), MESSAGE_LENGTH);

    Ok(Some(OwnerMessage { notes, text, rest }))
}
