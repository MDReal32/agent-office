use jiff::civil::Time;
use jiff::{Timestamp, ZonedDateTime};
use serde::{Deserialize, Serialize};

use crate::validation::validate::Validate;
use crate::work::text::is_time_between::is_time_between;
use crate::work::text::parse_time_of_day::parse_time_of_day;

/// The hours of every day in which the office may use all of the five-hour window, whatever stops count
/// otherwise. They may go over midnight, and `from` and `to` are times such as `09:00` in the company's time zone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct FullHours {
    pub enabled: bool,
    pub from: String,
    pub to: String,
}

impl Default for FullHours {
    fn default() -> Self {
        Self {
            enabled: false,
            from: "00:00".to_owned(),
            to: "09:00".to_owned(),
        }
    }
}

impl FullHours {
    pub fn are_on(&self, now: &ZonedDateTime) -> bool {
        self.enabled
            && self
                .range()
                .is_some_and(|(from, to)| is_time_between(now.time(), from, to))
    }

    /// When they begin the next time, None while they are switched off.
    pub fn next_start(&self, now: &ZonedDateTime) -> Option<Timestamp> {
        let (from, _) = self.range().filter(|_| self.enabled)?;
        let today = now.with().time(from).build().ok()?;
        if today > *now {
            return Some(today.timestamp());
        }

        Some(now.tomorrow().ok()?.with().time(from).build().ok()?.timestamp())
    }

    fn range(&self) -> Option<(Time, Time)> {
        Some((parse_time_of_day(&self.from)?, parse_time_of_day(&self.to)?))
    }
}

impl Validate for FullHours {
    fn validate(&self) -> Result<(), String> {
        for (field, value) in [("from", &self.from), ("to", &self.to)] {
            if parse_time_of_day(value).is_none() {
                return Err(format!("{field}: must be a time such as 09:00"));
            }
        }
        if self.range().is_some_and(|(from, to)| from == to) {
            return Err("to: must be another time than from".to_owned());
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use jiff::ZonedDateTime;

    use super::FullHours;

    fn hours(from: &str, to: &str) -> FullHours {
        FullHours {
            enabled: true,
            from: from.to_owned(),
            to: to.to_owned(),
        }
    }

    fn at(time: &str) -> ZonedDateTime {
        format!("2026-12-28T{time}[Asia/Baku]").parse().unwrap()
    }

    #[test]
    fn hold_from_their_start_until_their_end_also_over_midnight() {
        for (hours, on, off) in [
            (hours("09:00", "18:00"), ["09:00", "17:59"], ["08:59", "18:00"]),
            (hours("23:00", "07:30"), ["23:00", "07:29"], ["22:59", "07:30"]),
        ] {
            assert!(on.iter().all(|time| hours.are_on(&at(time))), "{hours:?}");
            assert!(off.iter().all(|time| !hours.are_on(&at(time))), "{hours:?}");
        }
        assert!(!FullHours::default().are_on(&at("03:00")));
    }

    #[test]
    fn begin_later_today_or_tomorrow() {
        let hours = hours("23:00", "07:00");

        assert_eq!(hours.next_start(&at("12:00")), Some(at("23:00").timestamp()));
        let tomorrow = "2026-12-29T23:00[Asia/Baku]".parse::<ZonedDateTime>().unwrap();
        assert_eq!(hours.next_start(&at("23:30")), Some(tomorrow.timestamp()));
        assert_eq!(FullHours::default().next_start(&at("12:00")), None);
    }
}
