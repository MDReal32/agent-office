mod support;

use std::sync::Arc;
use std::time::Duration;

use agent_office::office::send_message::SendMessage;
use agent_office::work::messages::ask_coordinator::ask_coordinator;
use agent_office::work::messages::give_up_after_some_tries::give_up_after_some_tries;
use agent_office::work::owner::owner_place::OwnerPlace;
use agent_office::work::store::incoming_message::IncomingMessage;
use agent_office::work::tasks::feature_state::FeatureState;
use agent_office::work::tasks::task_state::TaskState;
use futures_util::FutureExt;
use serde_json::{Value, json};

use support::play_good_agent::play_good_agent;
use support::scripted_claude::Script;
use support::scripted_turn::ScriptedTurn;
use support::until::until;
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

/// Agents that never answer, beside a coordinator that says `answer`.
fn silent_agents(answer: &'static str) -> Script {
    Arc::new(move |turn: ScriptedTurn| async move { turn.is_for_the_coordinator().then(|| json!(answer)) }.boxed())
}

/// Agents that never answer, beside a coordinator that uses one tool and says what it answered.
fn using(tool: &'static str, arguments: Value) -> Script {
    Arc::new(move |turn: ScriptedTurn| {
        let arguments = arguments.clone();
        async move {
            if !turn.is_for_the_coordinator() {
                return None;
            }

            Some(json!(turn.use_work_tool(tool, arguments).await))
        }
        .boxed()
    })
}

fn chat_message(text: &str) -> SendMessage {
    serde_json::from_value(json!({ "text": text })).unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn takes_a_line_as_a_task_and_works_on_it() {
    let office = WorkOffice::start(good_agents());

    assert_eq!(
        office.say("Shop: add a wish list").await,
        "On it. “add a wish list” is #1 for shop. I'm planning it now."
    );
    office.work_until(|office| office.has_passed(1)).await;

    assert!(office.told().is_empty(), "no word before there is a result");
}

#[tokio::test(flavor = "multi_thread")]
async fn takes_the_most_likely_project_and_says_so() {
    let office = WorkOffice::start_with(
        TWO_PROJECTS,
        using("add_task", json!({ "text": "let people pay by card" })),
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
    let office = WorkOffice::start(silent_agents("Two weeks."));
    office.claude.set_usage(97.0, 40.0);

    let status = office.say("status").await;
    assert!(status.contains("We hit our Claude limit"), "{status}");
    assert!(status.contains("5 hours: 97%, week: 40%"), "{status}");
    assert!(status.contains("shop: nothing to do"), "{status}");
    assert_eq!(
        office.say("shop: add a wish list").await,
        "On it. “add a wish list” is #1 for shop. Our Claude limit is used up for now, so the office starts it on Friday 1 January at 09:00."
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
    let office = WorkOffice::start(silent_agents("Okay."));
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
async fn asks_the_coordinator_what_is_not_plain_and_shows_the_talk_in_the_chat() {
    let office = WorkOffice::start(silent_agents("Two weeks, I think."));

    assert_eq!(office.say("how long will it take").await, "Two weeks, I think.");

    assert_eq!(
        office.chat(),
        [
            ("founder-owner".to_owned(), "how long will it take".to_owned()),
            ("pm-coordinator".to_owned(), "Two weeks, I think.".to_owned()),
        ]
    );
    let turn = &office.claude.turns()[0];
    assert!(turn.options.allowed_tools.contains(&"mcp__work__add_task".to_owned()));
    assert!(turn.options.append_system_prompt.contains("Projects:\n- shop"));
}

#[tokio::test(flavor = "multi_thread")]
async fn takes_what_the_coordinator_adds_once_and_shows_its_progress_under_the_answer() {
    let office = WorkOffice::start(using("add_task", json!({ "project": "shop", "text": "a wish list" })));
    let work = &office.state.work;
    office.state.pm.start();

    for text in ["people want to keep wishes", "you heard me about the wishes"] {
        work.receive(text, &OwnerPlace::General, text, &[]).unwrap();
        ask_coordinator(work, &office.state.pm).await.unwrap();
    }

    let notes = work.tools.store.notes().unwrap();
    assert_eq!(notes[0].feature_ids, [1]);
    assert_eq!(notes[1].feature_ids, [1]);
    assert_eq!(notes[1].text, "“a wish list” is under way already, as #1.");
    assert_eq!(work.tools.store.features().unwrap().len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn tells_the_coordinator_which_projects_there_are() {
    let office = WorkOffice::start(using("add_task", json!({ "project": "bakery", "text": "bread" })));

    assert_eq!(
        office.say("we need bread").await,
        "There is no project called bakery. There are: shop."
    );
    assert!(office.state.work.tools.store.features().unwrap().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn takes_the_owners_office_messages_and_lets_nobody_else_change_the_work() {
    let office = WorkOffice::start(using("change_work", json!({ "change": "pause" })));
    let state = &office.state;
    state.superadmin.claim("boss").unwrap();
    state.pm.start();

    state.chat.send("founder-guest", &chat_message("pause it all")).unwrap();
    until("the guest is answered", || office.chat().len() == 2).await;
    assert!(office.chat()[1].1.starts_with("Only the owner changes"));
    assert!(!state.work.is_paused().unwrap());
    assert!(state.work.tools.store.notes().unwrap().is_empty());

    state
        .chat
        .send("founder-boss", &chat_message("take a break, all of you"))
        .unwrap();
    assert_eq!(
        office.chat()[2],
        ("founder-boss".to_owned(), "take a break, all of you".to_owned())
    );
    ask_coordinator(&state.work, &state.pm).await.unwrap();

    assert!(state.work.is_paused().unwrap());
    let notes = state.work.tools.store.notes().unwrap();
    assert_eq!(notes[0].quote.as_deref(), Some("take a break, all of you"));
    assert!(notes[0].in_chat);
}

#[tokio::test(flavor = "multi_thread")]
async fn never_runs_a_guests_message_within_the_owners_turn() {
    let office = WorkOffice::start(Arc::new(|turn: ScriptedTurn| {
        async move {
            tokio::time::sleep(Duration::from_millis(300)).await;
            Some(json!(
                turn.use_work_tool("change_work", json!({ "change": "pause" })).await
            ))
        }
        .boxed()
    }));
    let state = &office.state;
    state.superadmin.claim("boss").unwrap();
    state.pm.start();

    state.chat.send("founder-boss", &chat_message("have a rest")).unwrap();
    let (asked, ()) = tokio::join!(ask_coordinator(&state.work, &state.pm), async {
        tokio::time::sleep(Duration::from_millis(100)).await;
        state.chat.send("founder-guest", &chat_message("and me")).unwrap();
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(
            office.claude.turns().len(),
            1,
            "the guest waits for the owner's turn to end"
        );
    });
    asked.unwrap();
    until("the guest is answered", || office.chat().len() == 4).await;

    assert!(office.chat()[3].1.starts_with("Only the owner changes"));
}

#[tokio::test(flavor = "multi_thread")]
async fn says_so_when_the_coordinator_cannot_answer() {
    let office = WorkOffice::start(Arc::new(|_| async { Some(json!("")) }.boxed()));
    assert_eq!(office.say("hmm the thing").await, "Okay 👍");

    let work = &office.state.work;
    let message = &IncomingMessage {
        id: 7,
        source_id: "office-1".to_owned(),
        place: OwnerPlace::General,
        text: "hmm the thing".to_owned(),
        image_ids: Vec::new(),
    };
    for _ in 0..2 {
        give_up_after_some_tries(work, std::slice::from_ref(message), "no credits").unwrap();
        assert!(office.told().is_empty());
    }
    give_up_after_some_tries(work, std::slice::from_ref(message), "no credits").unwrap();

    assert_eq!(
        office.told(),
        ["Sorry, I couldn't do anything with that: no credits. Can you say it another way?"]
    );
}
