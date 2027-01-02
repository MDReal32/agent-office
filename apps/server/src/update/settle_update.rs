use std::path::Path;

use super::constants::{MOST_TRIES, UPDATE_ATTEMPT, UPDATE_NOTE_FILE_NAME, UPDATE_TOPIC};
use super::update_attempt::UpdateAttempt;
use super::update_error::UpdateError;
use super::update_note::UpdateNote;
use crate::launch::remove_if_there::remove_if_there;
use crate::work::flow::work_tools::WorkTools;
use crate::work::owner::owner_note::OwnerNote;

/// Tells the owner how the update went that this office opened after, if it did. A version that didn't
/// open isn't tried again.
pub fn settle_update(
    tools: &WorkTools,
    run_directory: &Path,
    running: Option<&str>,
    project: &str,
) -> Result<(), UpdateError> {
    let file = run_directory.join(UPDATE_NOTE_FILE_NAME);
    if !file.exists() {
        return Ok(());
    }
    let note: UpdateNote = serde_json::from_slice(&std::fs::read(&file)?).map_err(std::io::Error::from)?;
    let runs_it = running == Some(note.commit.as_str());
    if note.has_failed || !runs_it {
        tools.store.set_value(
            UPDATE_ATTEMPT,
            &UpdateAttempt {
                commit: note.commit,
                tries: MOST_TRIES,
                retry_at: 0,
            },
        )?;
        tools.tell_owner(OwnerNote::news(
            UPDATE_TOPIC,
            format!(
                "My newest version didn't open, so I'm back on the one before and nothing is lost. Want us to look \
                 for the cause? Say “{project}: find out why the newest version doesn't open”."
            ),
        ));
    } else {
        tools.tell_owner(OwnerNote::news(UPDATE_TOPIC, describe_update(&note.features)));
    }

    Ok(remove_if_there(&file)?)
}

fn describe_update(features: &[String]) -> String {
    if features.is_empty() {
        return "I've updated myself and run my newest version now 🎉".to_owned();
    }
    let features: String = features.iter().map(|title| format!("\n- {title}")).collect();

    format!("I've updated myself 🎉 New in this version:{features}")
}
