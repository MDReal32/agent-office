use std::path::Path;

use super::desk_details::DeskDetails;
use crate::session::read_own_coordinator::read_own_coordinator;
use crate::workspace::office_config::OfficeConfig;

/// A coordinator with the models its workspace names for it, or else those of the office's own work.
/// `about` is told in the place of its agent file's description, which is for Claude Code.
pub fn describe_coordinator(root: &Path, config: &OfficeConfig, about: &str) -> DeskDetails {
    let own = read_own_coordinator(root, config).unwrap_or_else(|error| {
        tracing::warn!(%error, "the coordinator can't be described");
        Default::default()
    });

    DeskDetails {
        about: Some(about.to_owned()),
        model: own.model.or_else(|| Some(config.work.model.clone())),
        backup_model: own.backup_model.or_else(|| config.work.backup_model.clone()),
        effort: own.effort.or(Some(config.work.effort)),
        ..DeskDetails::default()
    }
}
