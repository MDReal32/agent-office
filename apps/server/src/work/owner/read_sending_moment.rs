use super::constants::{ANSWER_PATIENCE, LAST_NEWS};
use super::sending_moment::SendingMoment;
use crate::work::discord::threads::has_unheard_words::has_unheard_words;
use crate::work::flow::work_tools::WorkTools;
use crate::work::text::is_time_between::is_time_between;
use crate::work::text::parse_time_of_day::parse_time_of_day;

/// What decides now which notes the owner may be told. An answer waits a moment for the others to
/// what the owner wrote, so they come as one.
pub fn read_sending_moment(tools: &WorkTools) -> rusqlite::Result<SendingMoment> {
    let now = tools.clock.now();
    let config = &tools.config.owner_chat;
    let presence = &tools.presence;
    let hours = &config.quiet_hours;
    let is_quiet_time = parse_time_of_day(&hours.from)
        .zip(parse_time_of_day(&hours.to))
        .is_some_and(|(from, to)| is_time_between(tools.company_time().time(), from, to));
    let is_answering = presence.is_being_answered() || tools.store.has_unanswered()?;

    Ok(SendingMoment {
        now,
        is_quiet_time,
        is_talking: has_unheard_words(&tools.store)?
            || !presence.is_quiet(now, config.wait_for_more_seconds)
            || (is_answering && presence.wrote_within(now, ANSWER_PATIENCE)),
        last_news: tools.store.value(LAST_NEWS)?,
        news_wait: config.news_every_minutes * 60,
    })
}
