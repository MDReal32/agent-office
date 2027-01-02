use std::path::{Path, PathBuf};

use super::disconnect_error::DisconnectError;
use super::find_kept_folder::find_kept_folder;
use crate::multirepo::is_there::is_there;
use crate::multirepo::migration_journal::MigrationJournal;
use crate::workspace::constants::REPOSITORIES_DIRECTORY;

/// Moves a repository's folder out of a home's `repos` to where it is kept, with all it holds, and answers
/// that place.
pub fn keep_folder(home: &Path, name: &str, journal: &mut MigrationJournal) -> Result<PathBuf, DisconnectError> {
    let folder = Path::new(REPOSITORIES_DIRECTORY).join(name);
    let kept = find_kept_folder(home, name);
    let not_kept = |problem: std::io::Error| DisconnectError::NotKept {
        folder: folder.clone(),
        kept: kept.strip_prefix(home).unwrap_or(&kept).to_path_buf(),
        problem,
    };
    let missing: Vec<&Path> = kept
        .ancestors()
        .skip(1)
        .take_while(|parent| !is_there(parent))
        .collect();
    for parent in missing.into_iter().rev() {
        journal.create_folder(parent).map_err(&not_kept)?;
    }
    journal.move_entry(&home.join(&folder), &kept).map_err(&not_kept)?;

    Ok(kept)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    use super::keep_folder;
    use crate::multirepo::migration_journal::MigrationJournal;

    fn set_mode(folder: &Path, mode: u32) {
        fs::set_permissions(folder, fs::Permissions::from_mode(mode)).unwrap();
    }

    #[test]
    fn moves_a_folder_with_all_it_holds_and_takes_the_move_back() {
        let home = tempfile::tempdir().unwrap();
        let root = home.path();
        fs::create_dir_all(root.join("repos/shop")).unwrap();
        fs::write(root.join("repos/shop/.env"), "of the owner").unwrap();
        let mut journal = MigrationJournal::begin(root).unwrap();

        let kept = keep_folder(root, "shop", &mut journal).unwrap();

        assert_eq!(kept, root.join(".state/disconnected/shop"));
        assert_eq!(fs::read_to_string(kept.join(".env")).unwrap(), "of the owner");
        assert!(!root.join("repos/shop").exists());

        journal.undo_all().unwrap();

        assert_eq!(
            fs::read_to_string(root.join("repos/shop/.env")).unwrap(),
            "of the owner"
        );
        assert!(!root.join(".state").exists());
    }

    #[test]
    fn keeps_a_second_folder_of_a_name_beside_the_first() {
        let home = tempfile::tempdir().unwrap();
        let root = home.path();
        fs::create_dir_all(root.join("repos/shop")).unwrap();
        fs::create_dir_all(root.join(".state/disconnected/shop")).unwrap();
        fs::write(root.join(".state/disconnected/shop/earlier"), "").unwrap();
        let mut journal = MigrationJournal::begin(root).unwrap();

        let kept = keep_folder(root, "shop", &mut journal).unwrap();
        journal.commit().unwrap();

        assert_eq!(kept, root.join(".state/disconnected/shop-2"));
        assert!(kept.is_dir());
        assert!(root.join(".state/disconnected/shop/earlier").exists());
    }

    #[test]
    fn says_from_the_home_which_folder_couldnt_be_kept_and_why() {
        let home = tempfile::tempdir().unwrap();
        let root = home.path();
        fs::create_dir_all(root.join("repos/shop")).unwrap();
        fs::write(root.join("repos/shop/.env"), "of the owner").unwrap();
        fs::create_dir_all(root.join(".state/disconnected/shop")).unwrap();
        let mut journal = MigrationJournal::begin(root).unwrap();
        set_mode(&root.join(".state/disconnected"), 0o555);

        let refusal = keep_folder(root, "shop", &mut journal);
        set_mode(&root.join(".state/disconnected"), 0o755);

        assert_eq!(
            refusal.unwrap_err().to_string(),
            "repos/shop couldn't be moved to .state/disconnected/shop-2: the office isn't allowed to change one of these folders"
        );
        journal.undo_all().unwrap();
        assert_eq!(
            fs::read_to_string(root.join("repos/shop/.env")).unwrap(),
            "of the owner"
        );
    }

    #[test]
    fn says_the_same_when_the_place_it_is_kept_in_cant_be_made() {
        let home = tempfile::tempdir().unwrap();
        let root = home.path();
        fs::create_dir_all(root.join("repos/shop")).unwrap();
        fs::create_dir(root.join(".state")).unwrap();
        let mut journal = MigrationJournal::begin(root).unwrap();
        set_mode(&root.join(".state"), 0o555);

        let refusal = keep_folder(root, "shop", &mut journal);
        set_mode(&root.join(".state"), 0o755);

        assert_eq!(
            refusal.unwrap_err().to_string(),
            "repos/shop couldn't be moved to .state/disconnected/shop: the office isn't allowed to change one of these folders"
        );
        journal.undo_all().unwrap();
        assert!(root.join("repos/shop").is_dir());
    }
}
