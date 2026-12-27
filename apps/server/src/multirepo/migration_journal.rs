use std::fs::File;
use std::io::{Error, Result, Write};
use std::path::{Path, PathBuf};

use super::constants::{BACKUP_DIRECTORY, GITIGNORE_FILE, JOURNAL_FILE, MIGRATION_LOCK_FILE};
use super::journal_line::JournalLine;
use super::read_journal::read_journal;
use super::take_lock::take_lock;
use super::undo::undo;
use super::undo_step::UndoStep;
use crate::workspace::constants::MIGRATION_DIRECTORY;

/// Writes down how to take back each change of a migration before the change is made, in a folder of
/// the folder that migrates. So whatever ends a migration, even the process being killed, all it did
/// can be taken back. The folder is gone once the migration is over.
#[derive(Debug)]
pub struct MigrationJournal {
    root: PathBuf,
    file: File,
    /// Held until the migration is over, which tells a running one from one that was cut short.
    _lock: File,
    standing: Vec<UndoStep>,
    backups: usize,
}

impl MigrationJournal {
    pub fn begin(root: &Path) -> Result<Self> {
        let touched = UndoStep::Touched {
            folder: PathBuf::new(),
            modified: std::fs::metadata(root)?.modified()?,
        };
        let folder = root.join(MIGRATION_DIRECTORY);
        std::fs::create_dir(&folder)?;
        let begun = Self::open(root).and_then(|journal| {
            let mut journal = journal.ok_or_else(|| Error::other("another migration runs here"))?;
            std::fs::write(folder.join(GITIGNORE_FILE), "*\n")?;
            std::fs::create_dir(folder.join(BACKUP_DIRECTORY))?;
            journal.record(touched)?;
            Ok(journal)
        });
        if begun.is_err() {
            std::fs::remove_dir_all(&folder)?;
        }

        begun
    }

    /// Opens the journal of a migration that was cut short, or answers `None` while it still runs.
    pub fn open(root: &Path) -> Result<Option<Self>> {
        let folder = root.join(MIGRATION_DIRECTORY);
        let mut options = File::options();
        options.create(true).append(true);
        let lock = options.open(folder.join(MIGRATION_LOCK_FILE))?;
        if !take_lock(&lock)? {
            return Ok(None);
        }
        let journal = folder.join(JOURNAL_FILE);
        let standing = read_journal(&journal)?;

        Ok(Some(Self {
            root: root.to_path_buf(),
            file: options.open(journal)?,
            _lock: lock,
            standing,
            backups: 0,
        }))
    }

    pub fn folder(&self) -> PathBuf {
        self.root.join(MIGRATION_DIRECTORY)
    }

    pub fn has_changes(&self) -> bool {
        !self.standing.is_empty()
    }

    pub fn create_folder(&mut self, folder: &Path) -> Result<()> {
        self.record(UndoStep::CreatedFolder {
            folder: self.relative(folder),
        })?;

        std::fs::create_dir(folder)
    }

    pub fn create_file(&mut self, file: &Path, text: &str) -> Result<()> {
        self.expect_file(file)?;

        std::fs::write(file, text)
    }

    pub fn copy_file(&mut self, from: &Path, to: &Path) -> Result<()> {
        self.expect_file(to)?;
        std::fs::copy(from, to)?;

        Ok(())
    }

    /// Notes a file that another program is about to make.
    pub fn expect_file(&mut self, file: &Path) -> Result<()> {
        self.record(UndoStep::CreatedFile {
            file: self.relative(file),
        })
    }

    /// Notes a folder that is about to be made and filled, and may go with all it holds.
    pub fn expect_tree(&mut self, folder: &Path) -> Result<()> {
        self.record(UndoStep::CreatedTree {
            folder: self.relative(folder),
        })
    }

    pub fn move_entry(&mut self, from: &Path, to: &Path) -> Result<()> {
        self.record(UndoStep::Moved {
            from: self.relative(from),
            to: self.relative(to),
        })?;

        std::fs::rename(from, to).map_err(|error| {
            let moved = format!("{} couldn't move: {error}", from.display());
            Error::new(error.kind(), moved)
        })
    }

    /// Keeps a copy of a file that is about to change.
    pub fn back_up(&mut self, file: &Path) -> Result<()> {
        let backup = self.next_backup();
        std::fs::copy(file, &backup)?;

        self.record(UndoStep::Changed {
            file: self.relative(file),
            backup: self.relative(&backup),
            modified: std::fs::metadata(file)?.modified()?,
        })
    }

    /// Takes a file out of its folder until the migration is over, when it is removed.
    pub fn set_aside(&mut self, file: &Path) -> Result<PathBuf> {
        let backup = self.next_backup();
        self.move_entry(file, &backup)?;

        Ok(backup)
    }

    pub fn note_pause(&mut self, database: &Path) -> Result<()> {
        self.record(UndoStep::Paused {
            database: self.relative(database),
        })
    }

    /// Ends the migration for good: nothing can be taken back after it. Without its journal, what may
    /// be left of the folder means nothing.
    pub fn commit(&mut self) -> Result<()> {
        std::fs::remove_file(self.folder().join(JOURNAL_FILE))?;
        self.standing.clear();
        if let Err(error) = std::fs::remove_dir_all(self.folder()) {
            tracing::warn!(%error, folder = %self.folder().display(), "couldn't remove the migration's folder");
        }

        Ok(())
    }

    /// Takes every change back, the latest first. After an error the journal still holds the rest.
    pub fn undo_all(&mut self) -> Result<()> {
        while let Some(step) = self.standing.last() {
            if !matches!(step, UndoStep::Touched { .. }) {
                undo(step, &self.root)?;
            }
            self.write(&JournalLine::Undone)?;
            let undone = self.standing.pop();
            if let Some(UndoStep::Touched { .. }) = undone {
                std::fs::remove_dir_all(self.folder())?;
                return undone.iter().try_for_each(|step| undo(step, &self.root));
            }
        }

        std::fs::remove_dir_all(self.folder())
    }

    fn record(&mut self, step: UndoStep) -> Result<()> {
        self.write(&JournalLine::Doing(step.clone()))?;
        self.standing.push(step);

        Ok(())
    }

    fn write(&mut self, line: &JournalLine) -> Result<()> {
        let mut text = serde_json::to_string(line)?;
        text.push('\n');
        self.file.write_all(text.as_bytes())?;

        self.file.sync_data()
    }

    fn next_backup(&mut self) -> PathBuf {
        self.backups += 1;

        self.folder().join(BACKUP_DIRECTORY).join(self.backups.to_string())
    }

    fn relative(&self, path: &Path) -> PathBuf {
        path.strip_prefix(&self.root).unwrap_or(path).to_path_buf()
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::process::Command;
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::MigrationJournal;
    use crate::workspace::constants::MIGRATION_DIRECTORY;

    fn change_a_lot(journal: &mut MigrationJournal, root: &Path) {
        journal.move_entry(&root.join("repos"), &root.join("moved")).unwrap();
        journal.create_folder(&root.join("repos")).unwrap();
        journal
            .move_entry(&root.join("moved"), &root.join("repos/shop"))
            .unwrap();
        journal.back_up(&root.join("repos/shop/file")).unwrap();
        fs::write(root.join("repos/shop/file"), "changed").unwrap();
        journal.create_file(&root.join("office.yml"), "").unwrap();
    }

    #[test]
    fn takes_a_migration_back_that_was_killed_at_any_point_of_the_way_back() {
        let lines = {
            let folder = tempfile::tempdir().unwrap();
            fs::create_dir(folder.path().join("repos")).unwrap();
            fs::write(folder.path().join("repos/file"), "text").unwrap();
            let mut journal = MigrationJournal::begin(folder.path()).unwrap();
            change_a_lot(&mut journal, folder.path());
            journal.standing.len()
        };

        for undone in 0..lines {
            let folder = tempfile::tempdir().unwrap();
            let root = folder.path();
            fs::create_dir(root.join("repos")).unwrap();
            fs::write(root.join("repos/file"), "text").unwrap();
            let modified = fs::metadata(root).unwrap().modified().unwrap();
            let mut journal = MigrationJournal::begin(root).unwrap();
            change_a_lot(&mut journal, root);
            for _ in 0..undone {
                let step = journal.standing.pop().unwrap();
                super::undo(&step, root).unwrap();
                journal.write(&super::JournalLine::Undone).unwrap();
            }
            drop(journal);

            MigrationJournal::open(root).unwrap().unwrap().undo_all().unwrap();

            let left: Vec<_> = fs::read_dir(root)
                .unwrap()
                .map(|entry| entry.unwrap().file_name())
                .collect();
            assert_eq!(left, ["repos"], "after {undone}");
            assert_eq!(fs::read_to_string(root.join("repos/file")).unwrap(), "text");
            assert_eq!(fs::metadata(root).unwrap().modified().unwrap(), modified);
        }
    }

    #[test]
    fn tells_a_running_migration_from_one_that_was_cut_short() {
        let folder = tempfile::tempdir().unwrap();
        let journal = MigrationJournal::begin(folder.path()).unwrap();

        assert!(MigrationJournal::open(folder.path()).unwrap().is_none());
        drop(journal);
        assert!(MigrationJournal::open(folder.path()).unwrap().is_some());
    }

    #[test]
    fn is_not_kept_from_a_dead_migration_by_a_program_that_is_just_starting() {
        let folder = tempfile::tempdir().unwrap();
        let is_over = AtomicBool::new(false);
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    while !is_over.load(Ordering::Relaxed) {
                        Command::new("true").status().unwrap();
                    }
                });
            }
            let blocked = (0..300)
                .filter(|_| {
                    drop(MigrationJournal::begin(folder.path()).unwrap());
                    let opened = MigrationJournal::open(folder.path()).unwrap();
                    fs::remove_dir_all(folder.path().join(MIGRATION_DIRECTORY)).unwrap();
                    opened.is_none()
                })
                .count();
            is_over.store(true, Ordering::Relaxed);

            assert_eq!(blocked, 0);
        });
    }

    #[test]
    fn leaves_nothing_of_itself_once_it_is_over() {
        let folder = tempfile::tempdir().unwrap();
        let mut journal = MigrationJournal::begin(folder.path()).unwrap();
        journal.create_file(&folder.path().join("office.yml"), "").unwrap();

        journal.commit().unwrap();

        assert!(!folder.path().join(MIGRATION_DIRECTORY).exists());
        assert!(folder.path().join("office.yml").exists());
    }
}
