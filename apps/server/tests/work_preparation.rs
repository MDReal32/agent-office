mod support;

use std::sync::Arc;

use agent_office::work::controller::work_overview::WorkOverview;
use agent_office::work::preparation::constants::PREPARATION_TRIES;
use agent_office::work::preparation::preparation_state::PreparationState;
use futures_util::FutureExt;
use serde_json::json;
use support::play_good_agent::play_good_agent;
use support::scripted_claude::Script;
use support::work_office::WorkOffice;

const INTEGRATION: &str = "agent-office/integration";

fn states(office: &WorkOffice) -> Vec<PreparationState> {
    WorkOverview::read(&office.state.work)
        .unwrap()
        .projects
        .into_iter()
        .map(|project| project.preparation.state)
        .collect()
}

fn coordinator() -> Script {
    Arc::new(|turn| {
        async move {
            if turn.step() != "prepare" {
                return play_good_agent(turn).await;
            }
            assert!(turn.prompt.contains("- .claude/rules/docs.md"), "{}", turn.prompt);
            let rules = json!({
                "scoped": [{ "file": ".claude/rules/docs.md", "paths": ["docs/**/*.md"] }],
                "moved": [],
            });
            if turn.prompt.contains("first project brain") {
                return Some(json!({
                    "vision": [{ "text": "A shop for books.", "is_guess": true }],
                    "taste": [],
                    "architecture": [],
                    "decisions": [],
                    "never_do_this": [],
                    "rules": rules,
                }));
            }
            Some(rules)
        }
        .boxed()
    })
}

fn bring_rules(office: &WorkOffice) {
    office.owner_commits("docs/guide.md", "# Guide\n");
    office.owner_commits(".claude/rules/docs.md", "# Docs\n\n- Short sentences.\n");
}

#[tokio::test(flavor = "multi_thread")]
async fn prepares_a_project_nobody_asked_anything_of_and_its_first_task_goes_straight_to_the_plan() {
    let office = WorkOffice::start(coordinator());
    bring_rules(&office);
    office.forget_preparations();
    assert_eq!(states(&office), [PreparationState::Waiting]);
    let feature = office.ask_for("add a wish list");

    office.work_until(|office| office.has_passed(feature)).await;

    assert_eq!(states(&office), [PreparationState::Done]);
    assert_eq!(office.claude.steps(), ["prepare", "plan", "build", "review", "test"]);
    let rule = office.remote(&["show", &format!("{INTEGRATION}:.claude/rules/docs.md")]);
    assert!(rule.starts_with("---\npaths:\n  - \"docs/**/*.md\""), "{rule}");
    let brain = office.remote(&["show", &format!("{INTEGRATION}:.claude/office/project-brain.md")]);
    assert!(brain.contains("A shop for books."), "{brain}");
}

#[tokio::test(flavor = "multi_thread")]
async fn prepares_a_project_it_knew_before_once_and_leaves_its_brain() {
    let mut office = WorkOffice::start(coordinator());
    let feature = office.ask_for("add a wish list");
    office.work_until(|office| office.has_passed(feature)).await;
    let brain = format!("{INTEGRATION}:.claude/office/project-brain.md");
    let before = office.remote(&["show", &brain]);
    bring_rules(&office);
    office.forget_preparations();

    office
        .work_until(|office| states(office) == [PreparationState::Done])
        .await;
    office.restart().await;
    for _ in 0..5 {
        office.tick().await;
    }

    let prepared = office.claude.steps().iter().filter(|step| **step == "prepare").count();
    assert_eq!(prepared, 1, "{:?}", office.claude.steps());
    assert_eq!(office.remote(&["show", &brain]), before);
}

#[tokio::test(flavor = "multi_thread")]
async fn leaves_a_project_to_its_first_task_when_it_cannot_be_prepared() {
    let mut office = WorkOffice::start(Arc::new(|turn| {
        async move {
            if turn.step() == "prepare" {
                return Some(json!({ "nonsense": true }));
            }
            play_good_agent(turn).await
        }
        .boxed()
    }));
    bring_rules(&office);
    office.forget_preparations();
    let feature = office.ask_for("add a wish list");
    let tries = |office: &WorkOffice| office.claude.steps().iter().filter(|step| **step == "prepare").count();
    for _ in 0..PREPARATION_TRIES {
        let before = tries(&office);
        office.work_until(|office| tries(office) > before).await;
        office
            .work_until(|office| states(office) != [PreparationState::Running])
            .await;
        office.pass_time(600);
    }

    assert_eq!(states(&office), [PreparationState::Failed]);
    office.work_until(|office| office.has_passed(feature)).await;
    assert!(office.claude.steps().contains(&"learn"), "{:?}", office.claude.steps());
    assert_eq!(states(&office), [PreparationState::Done], "its first task learned it");
    office.restart().await;
    assert_eq!(states(&office), [PreparationState::Done]);
}
