use super::clean_ending::CleanEnding;
use super::clean_report::CleanReport;
use super::constants::ARCHIVE_CATEGORY;
use crate::company::join_words::join_words;

/// What the owner hears about a clean of the server: a line for each kind of change with the names, one
/// for what Discord refused with its reasons, and where the moved channels are. A clean that didn't get
/// to its end says why first, and still names what it changed until then.
pub fn describe_clean(report: &CleanReport, ending: CleanEnding) -> String {
    let quote = |names: Vec<&String>| names.into_iter().map(|name| format!("“{name}”")).collect::<Vec<_>>();
    let refused = report
        .refused
        .iter()
        .map(|refusal| format!("“{}” ({})", refusal.name, refusal.reason))
        .collect();
    let renamed = report
        .renamed_roles
        .iter()
        .map(|role| format!("“{}” to “{}”", role.old_name, role.new_name))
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
        ("Renamed roles", renamed),
        ("Discord refused", refused),
    ];
    let mut lines: Vec<String> = parts
        .iter()
        .filter(|(_, names)| !names.is_empty())
        .map(|(start, names)| format!("{start}: {}.", join_words(names)))
        .collect();
    if let Some(reason) = ending.describe(!lines.is_empty()) {
        lines.insert(0, reason);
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
    use crate::work::discord::server::clean_ending::CleanEnding;
    use crate::work::discord::server::clean_refusal::CleanRefusal;
    use crate::work::discord::server::clean_report::CleanReport;
    use crate::work::discord::server::renamed_role::RenamedRole;

    fn names(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    fn refusal(name: &str, reason: &str) -> CleanRefusal {
        CleanRefusal {
            name: name.to_owned(),
            reason: reason.to_owned(),
        }
    }

    fn renamed_role(old_name: &str, new_name: &str) -> RenamedRole {
        RenamedRole {
            old_name: old_name.to_owned(),
            new_name: new_name.to_owned(),
        }
    }

    /// A clean that deleted a channel and moved one before it ended early.
    fn begun() -> CleanReport {
        CleanReport {
            deleted_channels: names(&["General"]),
            moved_channels: names(&["tasks"]),
            ..CleanReport::default()
        }
    }

    #[test]
    fn names_everything_that_changed_and_what_discord_refused() {
        let report = CleanReport {
            deleted_channels: names(&["General", "chat"]),
            deleted_categories: names(&["Voice Channels"]),
            moved_channels: names(&["tasks", "plans"]),
            deleted_roles: names(&["Sam (Builder)"]),
            renamed_roles: vec![
                renamed_role("Sam (Builder)", "Nigar (Builder)"),
                renamed_role("Kim (QA)", "QA"),
            ],
            made_archive: true,
            refused: vec![
                refusal("staff", "Discord answered 403 Forbidden: Missing Permissions"),
                refusal("news", "Discord answered 400 Bad Request: The category is full."),
            ],
        };

        assert_eq!(
            describe_clean(&report, CleanEnding::Done),
            "Deleted as empty: “General”, “chat” and “Voice Channels”.\n\
            Moved into “archive” with all messages: “tasks” and “plans”.\n\
            Deleted roles nobody in the office has: “Sam (Builder)”.\n\
            Renamed roles: “Sam (Builder)” to “Nigar (Builder)” and “Kim (QA)” to “QA”.\n\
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
        let renamed = CleanReport {
            renamed_roles: vec![renamed_role("Sam (Builder)", "Builder")],
            ..CleanReport::default()
        };

        assert_eq!(
            describe_clean(&deleted, CleanEnding::Done),
            "Deleted as empty: “Voice Channels”."
        );
        assert_eq!(
            describe_clean(&renamed, CleanEnding::Done),
            "Renamed roles: “Sam (Builder)” to “Builder”."
        );
        assert_eq!(
            describe_clean(&refused, CleanEnding::Done),
            "Discord refused: “tasks” (Discord answered 403 Forbidden: Missing Permissions)."
        );
        assert_eq!(
            describe_clean(&moved, CleanEnding::Done),
            "Moved into “archive” with all messages: “tasks”.\n\
            Nothing with messages was deleted; you can delete “archive” yourself."
        );
    }

    #[test]
    fn says_when_nothing_changed() {
        let made_and_deleted_the_archive = CleanReport {
            made_archive: true,
            ..CleanReport::default()
        };

        for report in [CleanReport::default(), made_and_deleted_the_archive] {
            assert_eq!(
                describe_clean(&report, CleanEnding::Done),
                "The Discord server holds only what the office uses; nothing changed."
            );
        }
    }

    #[test]
    fn says_why_a_clean_broke_off_and_what_it_changed_until_then() {
        let failure = SendError::Forbidden("Discord answered 403 Forbidden: Missing Access".to_owned());

        assert_eq!(
            describe_clean(&CleanReport::default(), CleanEnding::Broken(&failure)),
            "I couldn't clean the Discord server: Discord answered 403 Forbidden: Missing Access. Write “clean the server” to try again."
        );
        assert_eq!(
            describe_clean(&begun(), CleanEnding::Broken(&failure)),
            "I couldn't finish cleaning the Discord server: Discord answered 403 Forbidden: Missing Access. Write “clean the server” to try again.\n\
            Deleted as empty: “General”.\n\
            Moved into “archive” with all messages: “tasks”.\n\
            Nothing with messages was deleted; you can delete “archive” yourself."
        );
    }

    #[test]
    fn says_why_a_wish_was_put_away_and_what_the_clean_changed_before() {
        assert_eq!(
            describe_clean(&CleanReport::default(), CleanEnding::OtherServer),
            "I didn't clean the Discord server, because the office is on another one now. Write “clean the server” to clean this one."
        );
        assert_eq!(
            describe_clean(&begun(), CleanEnding::OtherServer),
            "I didn't finish cleaning the Discord server, because the office is on another one now. Write “clean the server” to clean this one.\n\
            Deleted as empty: “General”.\n\
            Moved into “archive” with all messages: “tasks”.\n\
            Nothing with messages was deleted; you can delete “archive” yourself."
        );
        assert_eq!(
            describe_clean(&CleanReport::default(), CleanEnding::Held),
            "I keep off this Discord server until you answer about it, so I don't clean it."
        );
        assert_eq!(
            describe_clean(&begun(), CleanEnding::Held),
            "I keep off this Discord server until you answer about it, so I didn't finish cleaning it.\n\
            Deleted as empty: “General”.\n\
            Moved into “archive” with all messages: “tasks”.\n\
            Nothing with messages was deleted; you can delete “archive” yourself."
        );
    }
}
