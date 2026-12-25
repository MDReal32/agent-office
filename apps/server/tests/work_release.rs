mod support;

use std::sync::Arc;

use agent_office::work::tasks::feature_state::FeatureState;
use futures_util::FutureExt;
use serde_json::json;

use support::play_good_agent::{finished, play_good_agent};
use support::scripted_claude::Script;
use support::until::until;
use support::work_office::WorkOffice;

const RELEASE: &str = "agent-office/release";

const SIX_HOURS: i64 = 6 * 60 * 60;

const A_DAY: i64 = 24 * 60 * 60;

fn good_agents() -> Script {
    Arc::new(|turn| play_good_agent(turn).boxed())
}

fn releases(office: &WorkOffice) -> Vec<Vec<String>> {
    let mut calls = office.github.calls_to(&["pr", "create"]);
    calls.retain(|call| call.contains(&RELEASE.to_owned()));

    calls
}

async fn hear(office: &WorkOffice) -> String {
    let store = &office.state.work.tools.store;
    office.work_until(|_| !store.notes().unwrap().is_empty()).await;

    office.told().join("\n---\n")
}

#[tokio::test(flavor = "multi_thread")]
async fn takes_a_line_to_a_release_pull_request_and_sends_its_link_at_the_end_of_the_day() {
    let office = WorkOffice::start(good_agents());
    let main = office.remote(&["rev-parse", "main"]);
    let id = office.ask_for("add a wish list");

    office
        .work_until(|office| office.feature(id).state == FeatureState::Released)
        .await;

    let released = releases(&office);
    assert_eq!(released.len(), 1);
    let words = &released[0];
    assert!(words.windows(2).any(|pair| pair == ["--base", "main"]), "{words:?}");
    assert!(
        words.windows(2).any(|pair| pair == ["--title", "Release: Wish list"]),
        "{words:?}"
    );
    let text = words.last().unwrap();
    for expected in [
        "Anyone can keep a wish list.",
        "You asked for: add a wish list",
        "`feature-1/1.png` on the branch `agent-office/evidence`",
        "- Added a wish and opened the list again.",
        "- A list of a thousand wishes.",
        "- Keep it in a file. Why: It is small. Instead of: A database.",
        "**Revert**",
    ] {
        assert!(text.contains(expected), "{expected} is missing in:\n{text}");
    }
    assert_eq!(
        office.remote(&["show", "agent-office/evidence:feature-1/1.png"]),
        "a picture"
    );
    assert_eq!(
        Some(office.remote(&["rev-parse", RELEASE])),
        office.feature(id).passed_commit
    );
    assert_eq!(office.remote(&["rev-parse", "main"]), main);
    assert!(office.github.calls_to(&["pr", "merge"]).is_empty());

    office.told();
    office.tick().await;
    assert!(office.told().is_empty(), "the day isn't over");
    office.pass_time(SIX_HOURS);
    let url = "https://github.com/example-org/shop/pull/2";
    assert_eq!(
        hear(&office).await,
        format!("The shop release is ready 🎉 In it: Wish list.\nMerge it when you like it: {url}")
    );
    for _ in 0..3 {
        office.tick().await;
    }
    assert!(office.told().is_empty(), "once a day is enough");

    office.github.set_state("MERGED");
    office.pass_time(A_DAY);
    office
        .work_until(|office| office.feature(id).state == FeatureState::Shipped)
        .await;
    assert!(office.told().is_empty(), "nothing new to say");
}

#[tokio::test(flavor = "multi_thread")]
async fn says_why_there_is_no_release_when_the_test_did_not_pass() {
    let office = WorkOffice::start(Arc::new(|turn| {
        async move {
            if turn.step() != "test" {
                return play_good_agent(turn).await;
            }
            finished(&json!({
                "verdict": "blocked",
                "tried": [],
                "bugs": [],
                "not_verified": [],
                "blocked_by": "The app asks for a key nobody gave it.",
            }))
        }
        .boxed()
    }));
    let id = office.ask_for("add a wish list");
    office
        .work_until(|office| office.feature(id).state == FeatureState::Parked)
        .await;
    office.told();

    office.pass_time(SIX_HOURS);
    let said = hear(&office).await;

    assert!(said.contains("No shop release today, it's not ready:"), "{said}");
    assert!(said.contains("The app asks for a key nobody gave it."), "{said}");
    assert!(releases(&office).is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn brings_the_open_release_up_to_date_and_starts_another_after_a_merge() {
    let office = WorkOffice::start(good_agents());
    let first = office.ask_for("add a wish list");
    office
        .work_until(|office| office.feature(first).state == FeatureState::Released)
        .await;
    let second = office.ask_for("share the list");
    office
        .work_until(|office| office.feature(second).state == FeatureState::Released)
        .await;

    assert_eq!(releases(&office).len(), 1);
    assert_eq!(office.github.calls_to(&["pr", "edit"]).len(), 1);

    office.github.set_state("MERGED");
    let third = office.ask_for("print the list");
    office
        .work_until(|office| office.feature(third).state == FeatureState::Released)
        .await;

    assert_eq!(releases(&office).len(), 2);
    assert_eq!(office.feature(first).state, FeatureState::Shipped);
    assert_eq!(office.feature(second).state, FeatureState::Shipped);
    assert!(!releases(&office)[1].last().unwrap().contains("share the list"));
}

#[tokio::test(flavor = "multi_thread")]
async fn tries_again_when_github_was_down() {
    let office = WorkOffice::start(good_agents());
    office.github.set_down(true);
    let id = office.ask_for("add a wish list");
    office
        .work_until(|office| office.feature(id).state == FeatureState::Passed)
        .await;
    office.told();
    office.pass_time(SIX_HOURS);
    let said = hear(&office).await;
    assert!(
        said.contains("No shop release today, sorry. I can't open its pull request:"),
        "{said}"
    );

    office.github.set_down(false);
    office
        .work_until(|office| office.feature(id).state == FeatureState::Released)
        .await;

    assert_eq!(office.claude.steps().len(), 5, "no agent worked for it again");
}

#[tokio::test(flavor = "multi_thread")]
async fn settles_the_owners_conflicting_changes_and_tests_again_before_it_releases() {
    let office = WorkOffice::start(Arc::new(|turn| {
        async move {
            if turn.step() != "build" {
                return play_good_agent(turn).await;
            }
            let folder = turn.folder.clone();
            if turn.prompt.contains("Bring the owner's changes in") {
                let merge = support::work_office::try_git(&folder, &["merge", "--no-edit", "office/base"]);
                assert!(!merge, "it conflicts");
                turn.write("wishes.txt", "the owner's and the office's\n");
                support::work_office::git(&folder, &["add", "--all"]);
                support::work_office::git(&folder, &["commit", "--quiet", "--no-edit"]);
            } else {
                turn.write("wishes.txt", "the office's\n");
            }
            finished(&support::play_good_agent::build_report(&turn.prompt))
        }
        .boxed()
    }));
    office.github.set_down(true);
    let id = office.ask_for("add a wish list");
    office
        .work_until(|office| office.feature(id).state == FeatureState::Passed)
        .await;
    until("the release is given up for now", || {
        !office.state.work.releases.is_busy()
    })
    .await;
    office.owner_commits("wishes.txt", "the owner's\n");
    office.github.set_down(false);

    office
        .work_until(|office| office.feature(id).state == FeatureState::Released)
        .await;

    assert_eq!(
        office.remote(&["show", &format!("{RELEASE}:wishes.txt")]),
        "the owner's and the office's"
    );
    assert_eq!(
        office.claude.steps(),
        ["learn", "plan", "build", "review", "test", "build", "review", "test"]
    );
}
