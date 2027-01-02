use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};

use super::builder_run::BuilderRun;
use super::constants::HOURS_PER_DAY;
use super::count_reading::count_reading;
use super::find_builder_transcripts::find_builder_transcripts;
use super::reading_error::ReadingError;
use super::reading_report::reading_report;
use crate::launch::find_work_directory::find_work_directory;
use crate::settings::read_environment::read_environment;
use crate::workspace::find_office_layout::find_office_layout;

/// `agent-office reading`: what the builders of the office this runs in took in before their first change,
/// in the runs of the last `days` days whose transcripts Claude Code still keeps. It only reads.
pub fn measure_reading(days: u32) -> Result<String, ReadingError> {
    let current = std::env::current_dir().map_err(ReadingError::CurrentDirectory)?;
    let layout = find_office_layout(&current)?;
    let home = std::env::home_dir().ok_or(ReadingError::NoHome)?;
    let found = find_builder_transcripts(&find_work_directory(&layout.root, &home), &read_environment())?;
    let since = Timestamp::now()
        .saturating_sub(SignedDuration::from_hours(i64::from(days) * HOURS_PER_DAY))
        .unwrap_or(Timestamp::MIN);
    let mut unreadable = found.unreadable;
    let mut runs = Vec::new();
    for transcript in found
        .transcripts
        .into_iter()
        .filter(|transcript| transcript.started >= since)
    {
        let Ok(text) = std::fs::read_to_string(&transcript.file) else {
            unreadable += 1;
            continue;
        };
        runs.push(BuilderRun {
            project: transcript.project,
            started: transcript.started,
            count: count_reading(text.lines()),
        });
    }

    Ok(reading_report(&runs, unreadable, &TimeZone::system()))
}
