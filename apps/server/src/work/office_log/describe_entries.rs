use jiff::tz::TimeZone;

use super::constants::{ENTRY_LENGTH, NO_ENTRIES, SHOWN_ENTRIES};
use super::log_entry::LogEntry;
use crate::work::text::hide_secrets::hide_secrets;
use crate::work::text::shorten::shorten;

/// The newest of the entries, the oldest of them first, in the company's own time and without secrets.
pub fn describe_entries(entries: &[LogEntry], time_zone: &str) -> String {
    if entries.is_empty() {
        return NO_ENTRIES.to_owned();
    }
    let zone = TimeZone::get(time_zone).unwrap_or(TimeZone::UTC);
    let newest = &entries[entries.len().saturating_sub(SHOWN_ENTRIES)..];
    let lines: Vec<String> = newest
        .iter()
        .map(|entry| {
            let text = shorten(&hide_secrets(&entry.text), ENTRY_LENGTH);
            format!("{} {} {text}", write_time(&entry.time, &zone), entry.level)
        })
        .collect();
    let count = if newest.len() < entries.len() {
        format!("The newest {} of {} entries", newest.len(), entries.len())
    } else {
        "All entries that fit".to_owned()
    };

    format!("{count}, the newest last:\n{}", lines.join("\n"))
}

fn write_time(time: &str, zone: &TimeZone) -> String {
    time.parse::<jiff::Timestamp>().map_or_else(
        |_| time.to_owned(),
        |time| {
            time.to_zoned_datetime(zone.clone())
                .strftime("%Y-%m-%d %H:%M:%S")
                .to_string()
        },
    )
}

#[cfg(test)]
mod tests {
    use super::describe_entries;
    use crate::work::office_log::log_entry::LogEntry;

    fn entry(text: &str) -> LogEntry {
        LogEntry {
            time: "2026-12-31T11:00:07.981382Z".to_owned(),
            level: "ERROR".to_owned(),
            text: text.to_owned(),
        }
    }

    #[test]
    fn tells_the_companys_time_and_no_secret() {
        let told = describe_entries(&[entry("request failed token=abc")], "Asia/Baku");

        assert_eq!(
            told,
            "All entries that fit, the newest last:\n2026-12-31 15:00:07 ERROR request failed token=[hidden]"
        );
    }

    #[test]
    fn keeps_to_the_newest() {
        let entries: Vec<_> = (0..40).map(|number| entry(&format!("problem {number}"))).collect();

        let told = describe_entries(&entries, "UTC");

        assert!(told.starts_with("The newest 30 of 40 entries"), "{told}");
        assert!(told.ends_with("problem 39") && !told.contains("problem 9\n"), "{told}");
        assert_eq!(describe_entries(&[], "UTC"), "The log has nothing like that.");
    }
}
