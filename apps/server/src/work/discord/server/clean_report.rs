use serde::{Deserialize, Serialize};

use super::clean_refusal::CleanRefusal;
use super::renamed_role::RenamedRole;
use crate::work::discord::send_error::SendError;

/// What a clean of the server changed, by name, in all its tries, and what Discord refused in the last
/// one. One kept by a version that didn't know a kind of change yet reads as having none of that kind.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CleanReport {
    pub deleted_channels: Vec<String>,
    pub deleted_categories: Vec<String>,
    /// The channels that moved into the archive.
    pub moved_channels: Vec<String>,
    pub deleted_roles: Vec<String>,
    pub renamed_roles: Vec<RenamedRole>,
    /// Whether the clean made the archive itself, so its going again is no change to tell of.
    pub made_archive: bool,
    /// Never kept with the owner's wish, since the next try asks Discord for all of it again.
    #[serde(skip)]
    pub refused: Vec<CleanRefusal>,
}

impl CleanReport {
    /// Puts a change Discord refused into the report, so the clean goes on with the rest. Any other
    /// error comes back, and the clean is tried again.
    pub fn note_refusal(&mut self, name: &str, error: SendError) -> Result<(), SendError> {
        let (SendError::Forbidden(reason) | SendError::Refused(reason)) = error else {
            return Err(error);
        };
        tracing::warn!(item = name, %reason, "Discord refused a change in the clean of the server");
        self.refused.push(CleanRefusal {
            name: name.to_owned(),
            reason,
        });

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::CleanReport;
    use crate::work::discord::send_error::SendError;
    use crate::work::discord::server::clean_refusal::CleanRefusal;
    use crate::work::discord::server::renamed_role::RenamedRole;

    #[test]
    fn notes_a_refusal_and_gives_back_what_is_tried_again() {
        let mut report = CleanReport::default();

        report
            .note_refusal("tasks", SendError::Forbidden("Missing Permissions".to_owned()))
            .unwrap();
        report
            .note_refusal("plans", SendError::Refused("Maximum number of channels".to_owned()))
            .unwrap();
        let slowed = SendError::NotBefore {
            wait: Duration::from_secs(1),
            reason: "rate limited".to_owned(),
        };
        let unreachable = SendError::Unreachable("down".to_owned());

        assert_eq!(report.note_refusal("lobby", slowed.clone()), Err(slowed));
        assert_eq!(report.note_refusal("lobby", unreachable.clone()), Err(unreachable));
        assert_eq!(
            report.refused,
            [
                CleanRefusal {
                    name: "tasks".to_owned(),
                    reason: "Missing Permissions".to_owned(),
                },
                CleanRefusal {
                    name: "plans".to_owned(),
                    reason: "Maximum number of channels".to_owned(),
                },
            ]
        );
    }

    #[test]
    fn keeps_what_changed_and_not_what_discord_refused() {
        let mut report = CleanReport {
            deleted_channels: vec!["General".to_owned()],
            renamed_roles: vec![RenamedRole {
                old_name: "Sam (Builder)".to_owned(),
                new_name: "Builder".to_owned(),
            }],
            made_archive: true,
            ..CleanReport::default()
        };
        report
            .note_refusal("tasks", SendError::Forbidden("Missing Permissions".to_owned()))
            .unwrap();

        let kept: CleanReport = serde_json::from_str(&serde_json::to_string(&report).unwrap()).unwrap();

        report.refused.clear();
        assert_eq!(kept, report);
    }

    #[test]
    fn reads_what_was_kept_before_a_clean_renamed_roles() {
        let kept = r#"{
            "deleted_channels": ["General"],
            "deleted_categories": [],
            "moved_channels": [],
            "deleted_roles": ["Sam (Builder)"],
            "made_archive": false
        }"#;

        let report: CleanReport = serde_json::from_str(kept).unwrap();

        assert_eq!(
            report,
            CleanReport {
                deleted_channels: vec!["General".to_owned()],
                deleted_roles: vec!["Sam (Builder)".to_owned()],
                ..CleanReport::default()
            }
        );
    }
}
