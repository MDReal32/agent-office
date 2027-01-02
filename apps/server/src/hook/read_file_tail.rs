use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// The last `max_bytes` of a file as text, starting at a line. A file that isn't there yet is empty.
pub fn read_file_tail(path: &Path, max_bytes: u64) -> std::io::Result<String> {
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(String::new()),
        Err(error) => return Err(error),
    };
    let start = file.metadata()?.len().saturating_sub(max_bytes);
    file.seek(SeekFrom::Start(start))?;
    let mut bytes = Vec::new();
    file.take(max_bytes).read_to_end(&mut bytes)?;
    let text = String::from_utf8_lossy(&bytes);
    if start == 0 {
        return Ok(text.into_owned());
    }

    Ok(text
        .split_once('\n')
        .map(|(_, whole_lines)| whole_lines.to_owned())
        .unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::read_file_tail;

    #[test]
    fn reads_the_whole_lines_at_the_end_of_a_file() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("transcript.jsonl");
        assert_eq!(read_file_tail(&file, 10).unwrap(), "");

        std::fs::write(&file, "first\nsecond\nthird\n").unwrap();

        assert_eq!(read_file_tail(&file, 100).unwrap(), "first\nsecond\nthird\n");
        assert_eq!(read_file_tail(&file, 9).unwrap(), "third\n");
        assert_eq!(read_file_tail(&file, 3).unwrap(), "");
    }
}
