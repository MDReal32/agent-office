use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::constants::{OFFICE_NAME_FILE_NAME, OFFICES_DIRECTORY};
use crate::constants::OFFICE_HOME_DIRECTORY;

/// The file in the person's home that tells the plugin's hook about the office the workspace's run
/// folder names, or None when it names none. A repository may bring a run folder of its own, so
/// anything but a plain name, which could lead out of the home's folder, names no office.
pub fn find_hook_target(run_directory: &Path, home: &Path) -> std::io::Result<Option<PathBuf>> {
    let written = match std::fs::read(run_directory.join(OFFICE_NAME_FILE_NAME)) {
        Ok(written) => written,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let written = String::from_utf8_lossy(&written);
    let name = written.trim_end_matches('\n');
    let is_name = !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'));

    Ok(is_name.then(|| home.join(OFFICE_HOME_DIRECTORY).join(OFFICES_DIRECTORY).join(name)))
}

#[cfg(test)]
mod tests {
    use super::find_hook_target;
    use crate::launch::constants::OFFICE_NAME_FILE_NAME;

    #[test]
    fn finds_the_office_in_the_home_and_never_a_file_elsewhere() {
        let run_directory = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        let find = |written: &str| {
            std::fs::write(run_directory.path().join(OFFICE_NAME_FILE_NAME), written).unwrap();
            find_hook_target(run_directory.path(), home.path()).unwrap()
        };

        assert_eq!(find_hook_target(run_directory.path(), home.path()).unwrap(), None);
        assert_eq!(
            find("a-Name_1\n"),
            Some(home.path().join(".agent-office/offices/a-Name_1"))
        );
        for written in ["", "\n", "..", "../../.ssh/config", "/etc/passwd", "a\nb", "a b"] {
            assert_eq!(find(written), None, "{written:?}");
        }
    }
}
