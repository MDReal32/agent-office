use super::log_entry::LogEntry;

const LEVELS: [&str; 5] = ["ERROR", "WARN", "INFO", "DEBUG", "TRACE"];

/// The entries of a log. Lines after an entry belong to it until an empty one, since what the office
/// prints for people, such as its addresses, comes after an empty line and is no entry.
pub fn read_entries(log: &str) -> Vec<LogEntry> {
    let mut entries: Vec<LogEntry> = Vec::new();
    let mut is_inside = false;
    for line in log.lines() {
        if let Some(entry) = read_first_line(line) {
            entries.push(entry);
            is_inside = true;
        } else if line.trim().is_empty() {
            is_inside = false;
        } else if let Some(entry) = entries.last_mut().filter(|_| is_inside) {
            entry.text.push(' ');
            entry.text.push_str(line.trim());
        }
    }

    entries
}

fn read_first_line(line: &str) -> Option<LogEntry> {
    let (time, rest) = line.split_once(' ')?;
    time.parse::<jiff::Timestamp>().ok()?;
    let (level, text) = rest.trim_start().split_once(' ')?;

    LEVELS.contains(&level).then(|| LogEntry {
        time: time.to_owned(),
        level: level.to_owned(),
        text: text.trim().to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::read_entries;

    #[test]
    fn reads_entries_with_their_further_lines_and_nothing_printed_for_people() {
        let log = "\n  ➜  Local:    http://localhost:3500\n\n\
            2026-12-31T11:00:07.981382Z ERROR request failed error=no name left\nin the list\n\
            2026-12-31T11:01:52.729435Z  INFO the connection to Discord ended bot=\"coordinator\"\n\n\
            \u{20} ➜  Network:  http://192.168.1.20:3500\n";

        let entries = read_entries(log);

        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].text, "request failed error=no name left in the list");
        assert!(entries[0].is_problem() && !entries[1].is_problem());
        assert_eq!(entries[1].text, "the connection to Discord ended bot=\"coordinator\"");
    }
}
