use std::fs::File;
use std::io::{Error, ErrorKind, Result};
use std::path::Path;
use std::time::SystemTime;

use super::constants::FINDER_FILE;
use super::is_there::is_there;
use super::set_paused::set_paused;
use super::undo_step::UndoStep;

/// Takes one change back. It does nothing when the change was never made or is already taken back,
/// and refuses rather than remove anything the migration didn't make.
pub fn undo(step: &UndoStep, root: &Path) -> Result<()> {
    match step {
        UndoStep::Touched { folder, modified } => set_modified(&root.join(folder), *modified),
        UndoStep::Paused { database } => set_paused(&root.join(database), false).map_err(Error::other),
        UndoStep::CreatedFolder { folder } => remove_empty_folder(&root.join(folder)),
        UndoStep::CreatedFile { file } => unless_gone(std::fs::remove_file(root.join(file))),
        UndoStep::CreatedTree { folder } => unless_gone(std::fs::remove_dir_all(root.join(folder))),
        UndoStep::Moved { from, to } => move_back(&root.join(from), &root.join(to)),
        UndoStep::Changed { file, backup, modified } => restore(&root.join(file), &root.join(backup), *modified),
    }
}

fn unless_gone(removed: Result<()>) -> Result<()> {
    match removed {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        removed => removed,
    }
}

fn remove_empty_folder(folder: &Path) -> Result<()> {
    unless_gone(std::fs::remove_file(folder.join(FINDER_FILE)))?;

    unless_gone(std::fs::remove_dir(folder))
}

fn move_back(from: &Path, to: &Path) -> Result<()> {
    if !is_there(to) {
        if is_there(from) {
            return Ok(());
        }
        return Err(Error::new(ErrorKind::NotFound, format!("{} is gone", to.display())));
    }
    if is_there(from) {
        if from.file_name().is_none_or(|name| name != FINDER_FILE) {
            return Err(Error::new(
                ErrorKind::AlreadyExists,
                format!(
                    "{} was made anew, and {} can't go back there",
                    from.display(),
                    to.display()
                ),
            ));
        }
        std::fs::remove_file(from)?;
    }

    std::fs::rename(to, from)
}

fn restore(file: &Path, backup: &Path, modified: SystemTime) -> Result<()> {
    if std::fs::read(file).ok() != Some(std::fs::read(backup)?) {
        std::fs::copy(backup, file)?;
    }

    set_modified(file, modified)
}

fn set_modified(path: &Path, modified: SystemTime) -> Result<()> {
    File::open(path)?.set_modified(modified)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::time::{Duration, SystemTime};

    use super::undo;
    use crate::multirepo::undo_step::UndoStep;

    #[test]
    fn takes_each_change_back_and_may_do_so_twice() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        let modified = SystemTime::now() - Duration::from_secs(3600);
        fs::write(root.join("kept"), "as it was").unwrap();
        fs::write(root.join("changed"), "new text").unwrap();
        fs::write(root.join("backup"), "old text").unwrap();
        fs::write(root.join("made"), "").unwrap();
        fs::create_dir_all(root.join("tree/inside")).unwrap();
        fs::create_dir(root.join("empty")).unwrap();
        fs::rename(root.join("kept"), root.join("moved")).unwrap();
        let steps = [
            UndoStep::CreatedFile { file: "made".into() },
            UndoStep::CreatedTree { folder: "tree".into() },
            UndoStep::CreatedFolder { folder: "empty".into() },
            UndoStep::Moved {
                from: "kept".into(),
                to: "moved".into(),
            },
            UndoStep::Changed {
                file: "changed".into(),
                backup: "backup".into(),
                modified,
            },
        ];

        for step in steps.iter().chain(&steps) {
            undo(step, root).unwrap();
        }

        let mut left: Vec<_> = fs::read_dir(root)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        left.sort();
        assert_eq!(left, ["backup", "changed", "kept"]);
        assert_eq!(fs::read_to_string(root.join("kept")).unwrap(), "as it was");
        assert_eq!(fs::read_to_string(root.join("changed")).unwrap(), "old text");
        assert_eq!(
            fs::metadata(root.join("changed")).unwrap().modified().unwrap(),
            modified
        );
    }

    #[test]
    fn never_removes_or_replaces_what_the_migration_did_not_make() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        fs::create_dir(root.join("made")).unwrap();
        for file in ["made/of the owner", "from", "to"] {
            fs::write(root.join(file), file).unwrap();
        }
        let moved = |from: &str, to: &str| UndoStep::Moved {
            from: PathBuf::from(from),
            to: PathBuf::from(to),
        };

        assert!(undo(&UndoStep::CreatedFolder { folder: "made".into() }, root).is_err());
        assert!(undo(&moved("from", "to"), root).is_err());
        assert!(undo(&moved("lost", "gone"), root).is_err());

        for file in ["made/of the owner", "from", "to"] {
            assert_eq!(fs::read_to_string(root.join(file)).unwrap(), file);
        }
    }
}
