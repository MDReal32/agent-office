use jiff::{Timestamp, ZonedDateTime};

/// A moment as the owner reads it: the time alone when it is today.
pub fn describe_time(moment: i64, now: &ZonedDateTime) -> String {
    let moment = Timestamp::from_second(moment)
        .unwrap_or(Timestamp::UNIX_EPOCH)
        .to_zoned_datetime(now.time_zone().clone());
    if moment.date() == now.date() {
        return moment.strftime("%H:%M").to_string();
    }

    moment.strftime("%A %-d %B, %H:%M").to_string()
}
