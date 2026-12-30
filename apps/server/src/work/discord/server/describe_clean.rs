use super::clean_report::CleanReport;
use super::constants::ARCHIVE_CATEGORY;
use crate::company::join_words::join_words;
use crate::work::discord::send_error::SendError;

/// What the owner hears after a clean of the server: a line for each kind of change with the names,
/// one for what Discord refused with its reasons, and where the moved channels are. A clean that broke
/// off says why first, and still names what it changed until then.
pub fn describe_clean(report: &CleanReport, failure: Option<&SendError>) -> String {
    let quote = |names: Vec<&String>| names.into_iter().map(|name| format!("“{name}”")).collect::<Vec<_>>();
    let refused = report
        .refused
        .iter()
        .map(|refusal| format!("“{}” ({})", refusal.name, refusal.reason))
        .collect();
    let deleted = report.deleted_channels.iter().chain(&report.deleted_categories);
    let moved = format!("Moved into “{ARCHIVE_CATEGORY}” with all messages");
    let parts = [
        ("Deleted as empty", quote(deleted.collect())),
        (moved.as_str(), quote(report.moved_channels.iter().collect())),
        (
            "Deleted roles nobody in the office has",
            quote(report.deleted_roles.iter().collect()),
        ),
        ("Discord refused", refused),
    ];
    let mut lines: Vec<String> = parts
        .iter()
        .filter(|(_, names)| !names.is_empty())
        .map(|(start, names)| format!("{start}: {}.", join_words(names)))
        .collect();
    if let Some(error) = failure {
        let start = if lines.is_empty() {
            "I couldn't clean"
        } else {
            "I couldn't finish cleaning"
        };
        let ending = "Write “clean the server” to try again.";
        lines.insert(0, format!("{start} the Discord server: {error}. {ending}"));
    }
    if lines.is_empty() {
        return "The Discord server holds only what the office uses; nothing changed.".to_owned();
    }
    if !report.moved_channels.is_empty() {
        lines.push(format!(
            "Nothing with messages was deleted; you can delete “{ARCHIVE_CATEGORY}” yourself."
        ));
    }

    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::describe_clean;
    use crate::work::discord::send_error::SendError;
    use crate::work::discord::server::clean_refusal::CleanRefusal;
    use crate::work::discord::server::clean_report::CleanReport;

    fn names(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    fn refusal(name: &str, reason: &str) -> CleanRefusal {
        CleanRefusal {
            name: name.to_owned(),
            reason: reason.to_owned(),
        }
    }

    #[test]
    fn names_everything_that_changed_and_what_discord_refused() {
        let report = CleanReport {
            deleted_channels: names(&["General", "chat"]),
            deleted_categories: names(&["Voice Channels"]),
            moved_channels: names(&["tasks", "plans"]),
            deleted_roles: names(&["Sam (Builder)"]),
            refused: vec![
                refusal("staff", "Discord answered 403 Forbidden: Missing Permissions"),
                refusal("news", "Discord answered 400 Bad Request: The category is full."),
            ],
        };

        assert_eq!(
            describe_clean(&report, None),
            "Deleted as empty: “General”, “chat” and “Voice Channels”.\n\
            Moved into “archive” with all messages: “tasks” and “plans”.\n\
            Deleted roles nobody in the office has: “Sam (Builder)”.\n\
            Discord refused: “staff” (Discord answered 403 Forbidden: Missing Permissions) and “news” (Discord answered 400 Bad Request: The category is full.).\n\
            Nothing with messages was deleted; you can delete “archive” yourself."
        );
    }

    #[test]
    fn leaves_out_what_didnt_happen() {
        let deleted = CleanReport {
            deleted_categories: names(&["Voice Channels"]),
            ..CleanReport::default()
        };
        let refused = CleanReport {
            refused: vec![refusal("tasks", "Discord answered 403 Forbidden: Missing Permissions")],
            ..CleanReport::default()
        };
        let moved = CleanReport {
            moved_channels: names(&["tasks"]),
            ..CleanReport::default()
        };

        assert_eq!(describe_clean(&deleted, None), "Deleted as empty: “Voice Channels”.");
        assert_eq!(
            describe_clean(&refused, None),
            "Discord refused: “tasks” (Discord answered 403 Forbidden: Missing Permissions)."
        );
        assert_eq!(
            describe_clean(&moved, None),
            "Moved into “archive” with all messages: “tasks”.\n\
            Nothing with messages was deleted; you can delete “archive” yourself."
        );
    }

    #[test]
    fn says_when_nothing_changed() {
        assert_eq!(
            describe_clean(&CleanReport::default(), None),
            "The Discord server holds only what the office uses; nothing changed."
        );
    }

    #[test]
    fn says_why_a_clean_broke_off_and_what_it_changed_until_then() {
        let failure = SendError::Forbidden("Discord answered 403 Forbidden: Missing Access".to_owned());
        let begun = CleanReport {
            deleted_channels: names(&["General"]),
            moved_channels: names(&["tasks"]),
            ..CleanReport::default()
        };

        assert_eq!(
            describe_clean(&CleanReport::default(), Some(&failure)),
            "I couldn't clean the Discord server: Discord answered 403 Forbidden: Missing Access. Write “clean the server” to try again."
        );
        assert_eq!(
            describe_clean(&begun, Some(&failure)),
            "I couldn't finish cleaning the Discord server: Discord answered 403 Forbidden: Missing Access. Write “clean the server” to try again.\n\
            Deleted as empty: “General”.\n\
            Moved into “archive” with all messages: “tasks”.\n\
            Nothing with messages was deleted; you can delete “archive” yourself."
        );
    }
}
