use jiff::civil::Date;

use super::builder_run::BuilderRun;
use super::median::median;
use super::name_amount::name_amount;

/// A project's line for one day: how many builder runs began on it, how many of them ended without a
/// change, and the medians of what the others took in before their first change.
pub fn describe_reading_day(project: &str, day: Date, runs: &[&BuilderRun]) -> String {
    let changed: Vec<_> = runs.iter().map(|run| run.count).filter(|count| count.changed).collect();
    let without_change = match runs.len() - changed.len() {
        0 => String::new(),
        unchanged => format!(" ({unchanged} ended without a change)"),
    };
    let day_line = format!(
        "{project} on {day}: {}{without_change}.",
        name_amount(runs.len(), "builder run", "builder runs")
    );
    if changed.is_empty() {
        return day_line;
    }
    let files = median(changed.iter().map(|count| count.files).collect());
    let calls = median(changed.iter().map(|count| count.calls).collect());
    let characters = median(changed.iter().map(|count| count.characters).collect());

    format!(
        "{day_line} Before the first change: a median of {}, {} and {}.",
        name_amount(files, "file", "files"),
        name_amount(calls, "call", "calls"),
        name_amount(characters, "character", "characters")
    )
}
