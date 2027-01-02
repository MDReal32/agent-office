use std::io::{Error, ErrorKind, Result};
use std::path::Path;

use super::journal_line::JournalLine;
use super::undo_step::UndoStep;

/// The changes of a migration that still stand, the oldest first. A last line that was cut short is
/// left out: its change is made only after the line is written whole.
pub fn read_journal(file: &Path) -> Result<Vec<UndoStep>> {
    let text = match std::fs::read(file) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut standing = Vec::new();
    for line in text.split_inclusive(|&byte| byte == b'\n') {
        if !line.ends_with(b"\n") {
            break;
        }
        match serde_json::from_slice(line).map_err(Error::from)? {
            JournalLine::Doing(step) => standing.push(step),
            JournalLine::Undone => {
                standing.pop();
            }
        }
    }

    Ok(standing)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::read_journal;
    use crate::multirepo::journal_line::JournalLine;
    use crate::multirepo::undo_step::UndoStep;

    fn created(name: &str) -> UndoStep {
        UndoStep::CreatedFile {
            file: PathBuf::from(name),
        }
    }

    #[test]
    fn answers_what_still_stands_without_a_line_cut_short() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("journal.jsonl");
        assert_eq!(read_journal(&file).unwrap(), []);

        let lines: String = [
            JournalLine::Doing(created("one")),
            JournalLine::Doing(created("two")),
            JournalLine::Undone,
        ]
        .iter()
        .map(|line| serde_json::to_string(line).unwrap() + "\n")
        .collect();
        std::fs::write(&file, format!("{lines}{{\"doing\":{{\"created-f")).unwrap();

        assert_eq!(read_journal(&file).unwrap(), [created("one")]);
    }

    #[test]
    fn refuses_a_journal_it_cannot_read() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("journal.jsonl");
        std::fs::write(&file, "not a journal\n\"undone\"\n").unwrap();

        assert!(read_journal(&file).is_err());
    }
}
