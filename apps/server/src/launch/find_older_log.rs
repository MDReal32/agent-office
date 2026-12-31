use std::path::{Path, PathBuf};

/// Where the log goes that got too long.
pub fn find_older_log(log_file: &Path) -> PathBuf {
    log_file.with_extension("old.log")
}
