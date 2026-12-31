use std::collections::HashSet;
use std::io::ErrorKind;
use std::path::Path;

use super::describe_entries::describe_entries;
use super::find_other_names::find_other_names;
use super::is_about_others::is_about_others;
use super::log_reading::LogReading;
use super::log_scope::LogScope;
use super::read_entries::read_entries;
use crate::launch::find_older_log::find_older_log;
use crate::work::flow::work_tools::WorkTools;

/// The newest entries of the office's log that an agent of this `scope` may read and that fit what it
/// looks for.
pub fn read_office_log(tools: &WorkTools, scope: &LogScope, reading: &LogReading) -> Result<String, String> {
    let log = [find_older_log(&tools.log_file), tools.log_file.clone()]
        .iter()
        .map(|file| read_if_there(file))
        .collect::<std::io::Result<Vec<_>>>()
        .map_err(|error| format!("The log can't be read: {error}"))?
        .join("\n");
    let words: Vec<String> = reading.search.split_whitespace().map(str::to_lowercase).collect();
    let mut entries = read_entries(&log);
    entries.retain(|entry| {
        let text = entry.text.to_lowercase();
        (reading.everything || entry.is_problem()) && words.iter().all(|word| text.contains(word))
    });
    if let LogScope::Only(own) = scope {
        let others = find_other_names(&tools.projects(), &tools.floor_plan.current(), own);
        let numbers = find_own_numbers(tools, own).map_err(|error| error.to_string())?;
        entries.retain(|entry| !is_about_others(entry, &others, &numbers));
    }

    Ok(describe_entries(&entries, &tools.company.time_zone))
}

/// The tasks and features of the project or repository `own`, as the log writes them.
fn find_own_numbers(tools: &WorkTools, own: &str) -> rusqlite::Result<HashSet<String>> {
    let is_own = |project: &str| project == own || tools.office_of(project).is_some_and(|office| office.name == own);
    let tasks = tools.store.tasks()?;
    let features = tools.store.features()?;

    Ok(tasks
        .iter()
        .filter(|task| is_own(&task.project))
        .map(|task| format!("task_id={}", task.id))
        .chain(
            features
                .iter()
                .filter(|feature| is_own(&feature.project))
                .map(|feature| format!("feature={}", feature.id)),
        )
        .collect())
}

fn read_if_there(file: &Path) -> std::io::Result<String> {
    match std::fs::read(file) {
        Ok(bytes) => Ok(String::from_utf8_lossy(&bytes).into_owned()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(error),
    }
}
