use std::path::Path;

use super::constants::TEST_WORKSPACE;

/// A copy of the test workspace a test may change, removed when the test ends.
pub fn copy_test_workspace() -> tempfile::TempDir {
    let copy = tempfile::tempdir().unwrap();
    copy_directory(Path::new(TEST_WORKSPACE), copy.path());

    copy
}

pub fn copy_directory(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_directory(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}
