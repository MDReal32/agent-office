use jiff::ZonedDateTime;
use jiff::civil::{Date, Weekday};
use serde::{Deserialize, Serialize};

const DAY: i64 = 24 * 60 * 60;

/// How long a stop the owner chose holds before the usual one counts again: until its window starts anew, for so many
/// hours, or until the calendar turns, in the company's time zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StopHold {
    /// The window's own next reset.
    NextReset,
    Day,
    Week,
    /// 30 days.
    Month,
    NextDay,
    /// The next Monday.
    NextWeek,
    /// The first of the next month.
    NextMonth,
    Always,
}

impl StopHold {
    /// When it ends, None when it doesn't, or when the window's reset, `resets_at`, isn't known yet.
    pub fn ends_at(self, now: &ZonedDateTime, resets_at: Option<i64>) -> Option<i64> {
        let second = now.timestamp().as_second();

        match self {
            Self::NextReset => resets_at,
            Self::Day => Some(second + DAY),
            Self::Week => Some(second + 7 * DAY),
            Self::Month => Some(second + 30 * DAY),
            Self::NextDay => Some(start_of(now, now.date().tomorrow())),
            Self::NextWeek => Some(start_of(now, now.date().nth_weekday(1, Weekday::Monday))),
            Self::NextMonth => Some(start_of(now, now.date().last_of_month().tomorrow())),
            Self::Always => None,
        }
    }

    /// The shortest one that, chosen at `now`, doesn't end before `until`.
    pub fn reaching(until: Option<i64>, now: i64) -> Self {
        let Some(until) = until else {
            return Self::Always;
        };

        match until - now {
            ..=DAY => Self::Day,
            left if left <= 7 * DAY => Self::Week,
            _ => Self::Month,
        }
    }
}

/// When a day begins, or a day from now past the last one the calendar has.
fn start_of(now: &ZonedDateTime, date: Result<Date, jiff::Error>) -> i64 {
    date.and_then(|date| date.to_zoned_datetime(now.time_zone().clone()))
        .map_or_else(
            |_| now.timestamp().as_second() + DAY,
            |start| start.timestamp().as_second(),
        )
}

#[cfg(test)]
mod tests {
    use jiff::{Timestamp, ZonedDateTime};

    use super::{DAY, StopHold};

    fn end(hold: StopHold, now: &str) -> String {
        let now: ZonedDateTime = now.parse().unwrap();
        let end = Timestamp::from_second(hold.ends_at(&now, None).unwrap()).unwrap();

        end.to_zoned_datetime(now.time_zone().clone()).datetime().to_string()
    }

    #[test]
    fn ends_when_the_calendar_turns() {
        for (now, day, week, month) in [
            (
                "2026-12-31T00:25[Asia/Baku]",
                "2027-01-01T00:00:00",
                "2027-01-04T00:00:00",
                "2027-01-01T00:00:00",
            ),
            (
                "2027-02-01T00:00[Asia/Baku]",
                "2027-02-02T00:00:00",
                "2027-02-08T00:00:00",
                "2027-03-01T00:00:00",
            ),
            (
                "2027-03-28T01:30[Europe/Berlin]",
                "2027-03-29T00:00:00",
                "2027-03-29T00:00:00",
                "2027-04-01T00:00:00",
            ),
        ] {
            assert_eq!(end(StopHold::NextDay, now), day, "{now}");
            assert_eq!(end(StopHold::NextWeek, now), week, "{now}");
            assert_eq!(end(StopHold::NextMonth, now), month, "{now}");
        }
        assert_eq!(end(StopHold::Day, "2026-12-30T20:32[Asia/Baku]"), "2026-12-31T20:32:00");
    }

    #[test]
    fn ends_with_the_window_once_its_reset_is_known() {
        let now: ZonedDateTime = "2027-01-02T14:00[Asia/Baku]".parse().unwrap();

        assert_eq!(StopHold::NextReset.ends_at(&now, Some(7)), Some(7));
        assert_eq!(StopHold::NextReset.ends_at(&now, None), None);
        assert_eq!(StopHold::Always.ends_at(&now, Some(7)), None);
    }

    #[test]
    fn finds_the_shortest_hold_that_lasts_as_long() {
        for (until, expected) in [
            (Some(1), StopHold::Day),
            (Some(DAY), StopHold::Day),
            (Some(DAY + 1), StopHold::Week),
            (Some(8 * DAY), StopHold::Month),
            (None, StopHold::Always),
        ] {
            assert_eq!(StopHold::reaching(until, 0), expected, "{until:?}");
        }
    }
}
