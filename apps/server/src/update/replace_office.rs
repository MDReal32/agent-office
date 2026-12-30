use std::path::Path;

use super::constants::UPDATE_NOTE_FILE_NAME;
use super::open_version::open_version;
use super::point_to_version::point_to_version;
use super::restore_database::restore_database;
use super::save_database::save_database;
use super::update_note::UpdateNote;
use crate::launch::end_office::end_office;
use crate::launch::launch_error::LaunchError;
use crate::launch::remove_if_there::remove_if_there;
use crate::workspace::find_office_layout::find_office_layout;
use crate::workspace::office_layout::OfficeLayout;

/// `agent-office replace`: ends the office that runs here and opens another version of it. When that one
/// doesn't open or stay open, everything is put back and this version, which ran before, opens again.
pub async fn replace_office(version: &Path, on_network: bool) -> Result<(), LaunchError> {
    let current_directory = std::env::current_dir().map_err(LaunchError::CurrentDirectory)?;
    let layout = find_office_layout(&current_directory)?;
    let previous = std::env::current_exe().map_err(LaunchError::Background)?;
    end_office(&layout).await?;

    let saved = match save_database(&layout.database_file) {
        Ok(saved) => saved,
        Err(error) => {
            tracing::error!(%error, "the office stays on its version, since its database can't be saved");
            note_failure(&layout);
            return open_version(&previous, &layout, on_network).await;
        }
    };
    if let Err(error) = open_version(version, &layout, on_network).await {
        tracing::error!(%error, "the new version didn't open, so the one before comes back");
        end_office(&layout).await?;
        restore_database(&layout.database_file, &saved)?;
        note_failure(&layout);
        open_version(&previous, &layout, on_network).await?;
    } else if let Some(home) = std::env::home_dir()
        && let Err(error) = point_to_version(version, &home)
    {
        tracing::warn!(%error, "the link to the newest version can't be changed");
    }

    remove_if_there(&saved).map_err(LaunchError::RunDirectory)
}

/// Has the version that opens next tell the owner that the new one didn't. A note that can't be
/// changed only leaves it to that version to see that it isn't the new one.
fn note_failure(layout: &OfficeLayout) {
    let file = layout.run_directory.join(UPDATE_NOTE_FILE_NAME);
    let noted = std::fs::read(&file).and_then(|note| {
        let note: UpdateNote = serde_json::from_slice(&note)?;
        std::fs::write(
            &file,
            serde_json::to_vec(&UpdateNote {
                has_failed: true,
                ..note
            })?,
        )
    });
    if let Err(error) = noted {
        tracing::warn!(%error, "what became of the update can't be noted");
    }
}
