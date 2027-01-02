use super::describe_test_place::describe_test_place;
use super::list_last_passes::list_last_passes;
use super::release_facts::ReleaseFacts;
use crate::work::flow::add_new::add_new;
use crate::work::flow::find_red_flags::find_red_flags;
use crate::work::reports::red_flag_subject::RedFlagSubject;
use crate::work::repository::constants::EVIDENCE_BRANCH;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::task_kind::TaskKind;
use crate::work::tasks::task_state::TaskState;
use crate::work::text::one_line::one_line;

/// The release for somebody who doesn't read code: what could hurt first, then what is new, how it was
/// tried, and how to take it back.
pub fn write_release_text(facts: &ReleaseFacts<'_>) -> String {
    let red_flags = collect_red_flags(facts);
    let parts = [
        (
            "Red flags",
            or_none(
                &red_flags,
                "None: nothing here touches signing in, payments, stored data or permissions.",
            ),
        ),
        ("What is new", describe_features(facts.features)),
        ("Screenshots", describe_pictures(facts)),
        ("What was tried", describe_tests(facts.features)),
        (
            "Known risks, and what wasn't checked",
            or_none(&collect_risks(facts), "Nothing known."),
        ),
        ("How to take it back", describe_rollback(&red_flags)),
        ("Decided without you", describe_decisions(facts.features)),
        ("Parked, waiting for you", describe_parked(facts.parked)),
    ];

    parts
        .iter()
        .map(|(title, text)| format!("## {title}\n\n{text}"))
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn collect_red_flags(facts: &ReleaseFacts<'_>) -> Vec<String> {
    let mut flags = find_red_flags(facts.files);
    for feature in facts.features {
        add_new(&mut flags, feature.red_flags.iter().cloned());
    }

    flags
}

fn collect_risks(facts: &ReleaseFacts<'_>) -> Vec<String> {
    let mut risks = Vec::new();
    for feature in facts.features {
        add_new(&mut risks, feature.risks.iter().cloned());
        for test in list_last_passes(feature) {
            add_new(&mut risks, test.not_verified.iter().cloned());
        }
    }
    for feature in facts.parked.iter().chain(facts.cancelled) {
        let done: Vec<&str> = facts
            .tasks
            .iter()
            .filter(|task| {
                task.feature_id == feature.id
                    && task.kind == TaskKind::Build
                    && task.state == TaskState::Done
                    && task.commit.is_some()
            })
            .map(|task| task.title.as_str())
            .collect();
        if !done.is_empty() {
            risks.push(format!(
                "Parts of “{}” are in here although it isn't finished: {}.",
                feature.title,
                done.join("; ")
            ));
        }
    }

    risks
}

fn describe_features(features: &[Feature]) -> String {
    features
        .iter()
        .map(|feature| {
            format!(
                "### {}\n\n{}\n\nYou asked for: {}",
                one_line(&feature.title),
                feature.description.trim(),
                one_line(&feature.request)
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn describe_pictures(facts: &ReleaseFacts<'_>) -> String {
    if facts.pictures.is_empty() {
        return "None: the tests left no screenshots.".to_owned();
    }

    facts
        .pictures
        .iter()
        .map(|picture| {
            let title = facts
                .features
                .iter()
                .find(|feature| feature.id == picture.feature_id)
                .map_or("The app", |feature| feature.title.as_str());
            let name = format!("{}, {}", one_line(title), describe_test_place(picture.phase));
            facts.page.map_or_else(
                || format!("- {name}: `{}` on the branch `{EVIDENCE_BRANCH}`", picture.path),
                |page| format!("![{name}]({page}/blob/{EVIDENCE_BRANCH}/{}?raw=true)", picture.path),
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn describe_tests(features: &[Feature]) -> String {
    features
        .iter()
        .flat_map(|feature| {
            list_last_passes(feature).into_iter().map(|test| {
                let found = feature
                    .tests
                    .iter()
                    .filter(|earlier| earlier.phase == test.phase)
                    .flat_map(|earlier| earlier.bugs.iter())
                    .count();
                let fixed = match found {
                    0 => String::new(),
                    1 => " 1 bug found before was fixed.".to_owned(),
                    count => format!(" {count} bugs found before were fixed."),
                };
                format!(
                    "**{}, {}: passed.**{fixed}\n\n{}",
                    one_line(&feature.title),
                    describe_test_place(test.phase),
                    bullets(&test.tried)
                )
            })
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn describe_rollback(red_flags: &[String]) -> String {
    let touches_data = red_flags
        .iter()
        .any(|flag| flag.starts_with(RedFlagSubject::StoredData.heading()));
    let steps = "Open this pull request after merging it, press **Revert**, and merge the pull request that opens. The app is then as it was before.";
    if !touches_data {
        return steps.to_owned();
    }

    format!(
        "{steps}\n\nThis release touches stored data, which reverting doesn't bring back. Take a backup before you merge."
    )
}

fn describe_decisions(features: &[Feature]) -> String {
    let decisions: Vec<String> = features
        .iter()
        .flat_map(|feature| &feature.decisions)
        .map(|decision| {
            let rejected = if decision.rejected.trim().is_empty() {
                String::new()
            } else {
                format!(" Instead of: {}.", without_stop(&decision.rejected))
            };
            format!(
                "{}. Why: {}.{rejected}",
                without_stop(&decision.decision),
                without_stop(&decision.reason)
            )
        })
        .collect();

    or_none(&decisions, "Nothing.")
}

fn describe_parked(parked: &[Feature]) -> String {
    let parked: Vec<String> = parked
        .iter()
        .map(|feature| {
            format!(
                "#{} {}: {}",
                feature.id,
                feature.title,
                feature.reason.as_deref().unwrap_or("it can't go on")
            )
        })
        .collect();

    or_none(&parked, "Nothing.")
}

fn or_none(points: &[String], none: &str) -> String {
    if points.is_empty() {
        return none.to_owned();
    }

    bullets(points)
}

fn bullets(points: &[String]) -> String {
    points
        .iter()
        .map(|point| format!("- {}", one_line(point)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn without_stop(text: &str) -> String {
    one_line(text).trim_end_matches('.').to_owned()
}

#[cfg(test)]
mod tests {
    use super::write_release_text;
    use crate::work::release::release_facts::ReleaseFacts;
    use crate::work::release::release_picture::ReleasePicture;
    use crate::work::tasks::decision::Decision;
    use crate::work::tasks::feature::Feature;
    use crate::work::tasks::task_kind::TaskKind;
    use crate::work::tasks::task_phase::TaskPhase;
    use crate::work::tasks::task_state::TaskState;
    use crate::work::tasks::test_record::TestRecord;
    use crate::work::tasks::work_task::WorkTask;

    fn test(phase: TaskPhase, passed: bool, bugs: &[&str]) -> TestRecord {
        TestRecord {
            phase,
            commit: "abc".to_owned(),
            passed,
            tried: vec!["Added a wish.".to_owned()],
            bugs: bugs.iter().map(|&bug| bug.to_owned()).collect(),
            not_verified: vec![format!("Offline, passed: {passed}.")],
            screenshots: Vec::new(),
        }
    }

    #[test]
    fn puts_what_could_hurt_first_and_says_how_to_take_it_back() {
        let feature = Feature {
            id: 1,
            title: "Wish list".to_owned(),
            description: "Anyone can keep a wish list.".to_owned(),
            decisions: vec![Decision {
                decision: "Keep it in a table.".to_owned(),
                reason: "It lasts".to_owned(),
                rejected: "a file".to_owned(),
            }],
            tests: vec![
                test(TaskPhase::TestAlpha, false, &["A wish is lost"]),
                test(TaskPhase::TestAlpha, true, &[]),
            ],
            ..Feature::new("shop", "add a wish list")
        };
        let parked = Feature {
            id: 2,
            title: "Cards".to_owned(),
            reason: Some("no key".to_owned()),
            ..Feature::new("shop", "take cards")
        };
        let half = WorkTask {
            state: TaskState::Done,
            commit: Some("def".to_owned()),
            ..WorkTask::new(2, "shop", TaskKind::Build, "The card form")
        };
        let picture = ReleasePicture {
            feature_id: 1,
            phase: TaskPhase::TestAlpha,
            file: "a.png".into(),
            path: "feature-1/1.png".to_owned(),
        };

        let text = write_release_text(&ReleaseFacts {
            features: &[feature],
            parked: &[parked],
            cancelled: &[],
            tasks: &[half],
            files: &["db/migrations/1.sql".to_owned()],
            pictures: &[picture],
            page: Some("https://github.com/example-org/shop"),
        });

        assert!(text.starts_with("## Red flags\n\n- Touches stored data: `db/migrations/1.sql`"));
        for expected in [
            "### Wish list\n\nAnyone can keep a wish list.",
            "![Wish list, on alpha](https://github.com/example-org/shop/blob/agent-office/evidence/feature-1/1.png?raw=true)",
            "**Wish list, on alpha: passed.** 1 bug found before was fixed.\n\n- Added a wish.",
            "Parts of “Cards” are in here although it isn't finished: The card form.",
            "Take a backup before you merge.",
            "- Offline, passed: true.",
            "- Keep it in a table. Why: It lasts. Instead of: a file.",
            "- #2 Cards: no key",
        ] {
            assert!(text.contains(expected), "{expected} is missing in:\n{text}");
        }
        assert!(!text.contains("Offline, passed: false."), "a later test replaces it");
    }

    #[test]
    fn asks_for_a_backup_only_when_stored_data_is_touched() {
        let write = |flag: &str| {
            let feature = Feature {
                red_flags: vec![flag.to_owned()],
                ..Feature::new("shop", "add a wish list")
            };
            write_release_text(&ReleaseFacts {
                features: &[feature],
                parked: &[],
                cancelled: &[],
                tasks: &[],
                files: &["docs/handoffs/2026-12-27-session-faq.md".to_owned()],
                pictures: &[],
                page: None,
            })
        };

        assert!(write("Touches stored data: Wishes move to a table.").contains("Take a backup"));
        let harmless = write("Touches signing in: The form keeps no stored data.");
        assert!(!harmless.contains("Take a backup") && !harmless.contains("session-faq"));
    }
}
