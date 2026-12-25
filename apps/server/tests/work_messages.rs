mod support;

use std::sync::Arc;

use agent_office::work::tasks::feature_state::FeatureState;
use agent_office::work::tasks::task_state::TaskState;
use futures_util::FutureExt;
use serde_json::{Value, json};

use support::play_good_agent::play_good_agent;
use support::scripted_claude::Script;
use support::scripted_turn::ScriptedTurn;
use support::work_office::WorkOffice;

const TWO_PROJECTS: &str = "
work:
  projects:
    shop:
      also-called: [the shop]
      release-without-alpha: true
      app:
        start: open index.html
        url: http://localhost:4000
    bank:
      release-without-alpha: true
      app:
        start: open index.html
        url: http://localhost:4001
";

const BRAIN: &str = "agent-office/integration:.claude/office/project-brain.md";

fn good_agents() -> Script {
    Arc::new(|turn| play_good_agent(turn).boxed())
}

/// Agents that never answer, beside a model that understands a message as `understood`.
fn silent_agents(understood: Value) -> Script {
    Arc::new(move |turn: ScriptedTurn| {
        let understood = understood.clone();
        async move { turn.prompt.contains("<message>").then_some(understood) }.boxed()
    })
}

fn understood(kind: &str, feature: i64, text: &str, reply: &str) -> Value {
    json!({ "kind": kind, "project": "", "feature": feature, "text": text, "reply": reply })
}

#[tokio::test(flavor = "multi_thread")]
async fn takes_a_line_as_a_task_and_works_on_it() {
    let office = WorkOffice::start(good_agents());

    assert_eq!(
        office.say("Shop: add a wish list").await,
        "On it. “add a wish list” is #1 for shop. I'm planning it now, and the plan will show up here."
    );
    office.work_until(|office| office.has_passed(1)).await;

    assert!(office.told().is_empty(), "no word before there is a result");
}

#[tokio::test(flavor = "multi_thread")]
async fn takes_the_most_likely_project_and_says_so() {
    let office = WorkOffice::start_with(
        TWO_PROJECTS,
        silent_agents(understood("new_task", 0, "let people pay by card", "")),
    );

    assert!(
        office
            .say("bank: add accounts")
            .await
            .contains("“add accounts” is #1 for bank.")
    );
    let said = office.say("let people pay by card").await;

    assert!(
        said.contains("is #2 for bank. You didn't say which project, so I guessed."),
        "{said}"
    );
    assert_eq!(office.feature(2).request, "let people pay by card");
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_and_queues_while_the_limits_stop_the_work() {
    let office = WorkOffice::start(silent_agents(understood("question", 0, "", "Two weeks.")));
    office.claude.set_usage(97.0, 40.0);

    let status = office.say("status").await;
    assert!(status.contains("We hit our Claude limit"), "{status}");
    assert!(status.contains("5 hours: 97%, week: 40%"), "{status}");
    assert!(status.contains("shop: nothing to do"), "{status}");
    assert_eq!(
        office.say("shop: add a wish list").await,
        "On it. “add a wish list” is #1 for shop. Our Claude limit is used up for now, so I start on Friday 1 January at 09:00."
    );
    let said = office.say("how long will the wish list take").await;
    assert!(
        said.starts_with("I have to think about “how long will the wish list take”"),
        "{said}"
    );
    assert!(office.claude.turns().is_empty(), "no model was asked anything");

    office.claude.set_usage(1.0, 40.0);
    office.pass_time(60 * 60);
    let later = office.say("status").await;
    assert!(later.contains("Two weeks."), "the kept message is answered: {later}");
}

#[tokio::test(flavor = "multi_thread")]
async fn pauses_and_resumes_everything_or_one_feature() {
    let office = WorkOffice::start(good_agents());
    office.say("shop: add a wish list").await;
    office.say("shop: share the list").await;

    office.say("pause").await;
    for _ in 0..3 {
        office.tick().await;
    }
    assert!(office.claude.turns().is_empty());
    assert!(
        office
            .say("status")
            .await
            .starts_with("We're paused, like you asked. Say “resume”")
    );

    office.say("pause #1").await;
    assert_eq!(office.say("resume").await, "We're back on it.");
    office.work_until(|office| office.has_passed(2)).await;
    assert_eq!(office.feature(1).state, FeatureState::Parked);

    assert_eq!(office.say("resume #1").await, "“add a wish list” is back in the queue.");
    office.work_until(|office| office.has_passed(1)).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn cancels_a_running_feature_and_puts_another_first() {
    let office = WorkOffice::start(silent_agents(Value::Null));
    for text in ["shop: one", "shop: two", "shop: three"] {
        office.say(text).await;
    }
    assert_eq!(
        office.say("#3 first").await,
        "Done. “three” goes before the others in shop now."
    );
    office.work_until(|office| office.state.work.running_count() == 1).await;
    assert_eq!(office.feature(3).state, FeatureState::Active);

    assert_eq!(office.say("cancel #3").await, "Okay, “three” is dropped.");
    office
        .work_until(|office| office.feature(1).state == FeatureState::Active)
        .await;

    assert_eq!(office.tasks()[0].state, TaskState::Cancelled);
    assert_eq!(
        office.say("cancel #9").await,
        "I don't have a #9. Say “status” and I'll show you the list."
    );
    assert!(office.say("cancel").await.starts_with("Which one?"));
}

#[tokio::test(flavor = "multi_thread")]
async fn keeps_a_correction_in_the_brain_and_still_learns_the_project() {
    let office = WorkOffice::start(good_agents());

    assert_eq!(
        office.say("shop: never use a purple button").await,
        "Got it, that's a rule for shop now: “never use a purple button”."
    );
    assert!(
        office
            .remote(&["show", BRAIN])
            .contains("- R1: never use a purple button *(owner)*")
    );
    office.say("shop: add a wish list").await;
    office.work_until(|office| office.has_passed(1)).await;

    assert_eq!(office.claude.steps()[0], "learn");
    let brain = office.remote(&["show", BRAIN]);
    assert!(brain.contains("- R1: never use a purple button *(owner)*"), "{brain}");
    assert!(brain.contains("A shop for books."), "{brain}");
    let build = &office.claude.turns()[2];
    assert!(build.prompt.contains("never use a purple button"), "{}", build.prompt);
}

#[tokio::test(flavor = "multi_thread")]
async fn refuses_what_only_the_owner_does() {
    let office = WorkOffice::start(silent_agents(understood("only_the_owner", 0, "", "")));

    let said = office.say("merge the release and deploy it to production").await;

    assert!(said.starts_with("That one is only for you"), "{said}");
    assert!(office.github.calls_to(&["pr", "merge"]).is_empty());
    assert!(office.state.work.tools.store.features().unwrap().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn says_so_when_a_message_cannot_be_understood() {
    let office = WorkOffice::start(silent_agents(json!({ "kind": "nonsense" })));

    assert_eq!(office.say("hmm the thing").await, "");
    office.say("status").await;
    let said = office.say("status").await;

    assert!(said.contains("I couldn't do anything with “hmm the thing”"), "{said}");
    assert!(office.state.work.tools.store.incoming().unwrap().is_empty());
}
