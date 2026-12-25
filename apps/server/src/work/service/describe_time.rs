use jiff::{Timestamp, ZonedDateTime};

/// A moment as the owner reads it: “at” the time alone when it is today, else “on” its day.
pub fn describe_time(moment: i64, now: &ZonedDateTime) -> String {
    let moment = Timestamp::from_second(moment)
        .unwrap_or(Timestamp::UNIX_EPOCH)
        .to_zoned_datetime(now.time_zone().clone());
    if moment.date() == now.date() {
        return moment.strftime("at %H:%M").to_string();
    }

    moment.strftime("on %A %-d %B at %H:%M").to_string()
}
