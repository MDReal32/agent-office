use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::Path;

use super::constants::LOG_LIMIT;
use super::find_older_log::find_older_log;

/// Opens the log to write on after what earlier starts left, so a restart loses no trace of a failure.
/// One over the limit becomes the older log first, in place of the one before. Answers the file and
/// where this start's part begins.
pub fn open_log_file(log_file: &Path) -> std::io::Result<(File, u64)> {
    let length = match std::fs::metadata(log_file) {
        Ok(log) => log.len(),
        Err(error) if error.kind() == ErrorKind::NotFound => 0,
        Err(error) => return Err(error),
    };
    if length > LOG_LIMIT {
        std::fs::rename(log_file, find_older_log(log_file))?;
    }
    let mut log = OpenOptions::new().create(true).append(true).open(log_file)?;
    if log.metadata()?.len() > 0 {
        log.write_all(b"\n")?;
    }
    let start = log.metadata()?.len();

    Ok((log, start))
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::open_log_file;
    use crate::launch::constants::LOG_LIMIT;
    use crate::launch::find_older_log::find_older_log;
    use crate::launch::read_log_tail::read_log_tail;

    #[test]
    fn writes_on_and_tells_where_this_start_begins() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("office.log");
        for (text, tail) in [("first\n", "first"), ("second\n", "second")] {
            let (mut log, start) = open_log_file(&file).unwrap();
            log.write_all(text.as_bytes()).unwrap();

            assert_eq!(read_log_tail(&file, start).unwrap(), tail);
        }

        assert_eq!(std::fs::read_to_string(&file).unwrap(), "first\n\nsecond\n");
        assert!(!find_older_log(&file).exists());
    }

    #[test]
    fn puts_a_long_log_aside() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("office.log");
        let long = "x".repeat(usize::try_from(LOG_LIMIT).unwrap() + 1);
        std::fs::write(&file, &long).unwrap();

        let (_, start) = open_log_file(&file).unwrap();

        assert_eq!(start, 0);
        assert_eq!(std::fs::read_to_string(find_older_log(&file)).unwrap(), long);
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "");
    }
}
