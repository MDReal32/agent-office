use super::migration_journal::MigrationJournal;
use crate::workspace::office_layout::OfficeLayout;

/// A home whose migration is done but for its office being open, until when it can be taken back.
#[derive(Debug)]
pub struct MigratedOffice {
    pub home: OfficeLayout,
    pub journal: MigrationJournal,
    /// Whether the office ran before it moved.
    pub was_running: bool,
    /// Whether setup was done, without which no office opens.
    pub can_start: bool,
}
