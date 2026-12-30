use std::fs::File;
use std::process::{Command, Stdio};

use super::built_update::BuiltUpdate;
use super::constants::{UPDATE_LOG_FILE_NAME, UPDATE_NOTE_FILE_NAME};
use super::update_note::UpdateNote;
use crate::launch::detach_program::detach_program;
use crate::workspace::office_layout::OfficeLayout;

/// Starts this same version as the one that stops this office and opens the new version, or this one
/// again: it is known to work, and an office can't start its own successor once it has ended.
pub fn hand_over(layout: &OfficeLayout, update: &BuiltUpdate, on_network: bool) -> std::io::Result<()> {
    let note = UpdateNote {
        commit: update.commit.clone(),
        features: update.features.clone(),
        has_failed: false,
    };
    std::fs::write(
        layout.run_directory.join(UPDATE_NOTE_FILE_NAME),
        serde_json::to_vec(&note)?,
    )?;
    let log = File::create(layout.run_directory.join(UPDATE_LOG_FILE_NAME))?;
    let mut command = Command::new(std::env::current_exe()?);
    command
        .arg("replace")
        .arg(&update.executable)
        .args(on_network.then_some("--host"))
        .current_dir(&layout.root)
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log);
    detach_program(&mut command);

    command.spawn().map(drop)
}
