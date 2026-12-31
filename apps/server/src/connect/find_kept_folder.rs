use std::path::{Path, PathBuf};

use super::constants::DISCONNECTED_DIRECTORY;
use crate::multirepo::is_there::is_there;

/// Where the folder of a repository that leaves a home is kept: under its name, or with the first number
/// that is free there when an earlier one is kept under that name.
pub fn find_kept_folder(home: &Path, name: &str) -> PathBuf {
    let kept = home.join(DISCONNECTED_DIRECTORY);
    let mut folder = kept.join(name);
    let mut number = 2;
    while is_there(&folder) {
        folder = kept.join(format!("{name}-{number}"));
        number += 1;
    }

    folder
}

#[cfg(test)]
mod tests {
    use super::find_kept_folder;
    use crate::connect::constants::DISCONNECTED_DIRECTORY;

    #[test]
    fn keeps_a_folder_under_its_name_or_the_first_free_number() {
        let home = tempfile::tempdir().unwrap();
        let kept = home.path().join(DISCONNECTED_DIRECTORY);

        assert_eq!(find_kept_folder(home.path(), "shop"), kept.join("shop"));

        std::fs::create_dir_all(kept.join("shop")).unwrap();
        assert_eq!(find_kept_folder(home.path(), "shop"), kept.join("shop-2"));

        std::fs::write(kept.join("shop-2"), "").unwrap();
        assert_eq!(find_kept_folder(home.path(), "shop"), kept.join("shop-3"));
        assert_eq!(find_kept_folder(home.path(), "blog"), kept.join("blog"));
    }
}
