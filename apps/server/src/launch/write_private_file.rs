use std::fs::File;
use std::io::Write;
use std::path::Path;

/// Writes a new file that only its owner can read, from the moment it exists. Windows keeps a user's
/// files private through their profile's permissions instead.
pub fn write_private_file(file: &Path, content: &str) -> std::io::Result<()> {
    let mut options = File::options();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;

        options.mode(0o600);
    }

    options.open(file)?.write_all(content.as_bytes())
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::write_private_file;

    #[test]
    fn writes_a_file_only_its_owner_reads_and_never_over_another() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("hook");

        write_private_file(&file, "secret\n").unwrap();

        assert_eq!(std::fs::read_to_string(&file).unwrap(), "secret\n");
        let mode = std::fs::metadata(&file).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        assert!(write_private_file(&file, "other\n").is_err());
    }
}
