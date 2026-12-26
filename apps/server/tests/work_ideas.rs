mod support;

use std::sync::Arc;

use agent_office::work::ideas::idea::Idea;
use agent_office::work::ideas::idea_state::IdeaState;
use agent_office::work::talk::speaker::Speaker;
use agent_office::work::tasks::feature_state::FeatureState;
use futures_util::FutureExt;
use serde_json::{Value, json};

use support::play_good_agent::play_good_agent;
use support::scripted_claude::Script;
use support::scripted_turn::ScriptedTurn;
use support::work_office::{SHOP, WorkOffice};

const SIX_HOURS: i64 = 6 * 60 * 60;
const A_DAY: i64 = 24 * 60 * 60;
const TITLE: &str = "Gift cards";
const TEXT: &str = "People buy a card and send it to a friend.";
const TICKET: &str = "https://github.com/example-org/shop/issues/1";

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

fn office_with_tickets() -> WorkOffice {
    let config = format!("{SHOP}      tasks:\n        platform: github\n");

    WorkOffice::start_with(&config, Arc::new(|turn| play_good_agent(turn).boxed()))
}

fn propose(office: &WorkOffice, title: &str, text: &str) -> i64 {
    let ideas = &office.state.work.tools.ideas;

    ideas.add("shop", Speaker::Coordinator, title, text).unwrap().id
}

fn decide(office: &WorkOffice, id: i64, verdict: IdeaState, reason: Option<&str>) {
    let ideas = &office.state.work.tools.ideas;

    assert!(ideas.decide(id, verdict, None, reason.map(str::to_owned)).unwrap());
}

fn ideas(office: &WorkOffice) -> Vec<Idea> {
    office.state.work.tools.ideas.store.ideas().unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn proposes_an_idea_when_the_owner_wants_one() {
    let office = WorkOffice::start(using("propose_idea", json!({ "title": TITLE, "text": TEXT })));

    let said = office.say("any ideas for the shop?").await;

    assert!(said.contains("It's idea 1 for shop now"), "{said}");
    let idea = &ideas(&office)[0];
    assert_eq!((idea.title.as_str(), idea.state), (TITLE, IdeaState::Open));
    assert!(office.state.work.tools.store.features().unwrap().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn brings_nothing_up_twice() {
    let again = json!({ "title": "Send a gift card", "text": "Cards for friends." });
    let office = WorkOffice::start(using("propose_idea", again));
    let id = propose(&office, TITLE, TEXT);
    decide(&office, id, IdeaState::Rejected, Some("Nobody here sends cards."));

    let said = office.say("any ideas?").await;

    assert!(said.contains("Not posted, since it looks like this:"), "{said}");
    assert!(
        said.contains("idea 1 “Gift cards”, rejected: Nobody here sends cards."),
        "{said}"
    );
    assert_eq!(ideas(&office).len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn knows_what_was_asked_for_from_a_new_idea() {
    let idea = json!({ "title": TITLE, "text": TEXT, "is_different": true });
    let office = WorkOffice::start(using("propose_idea", idea));
    office.ask_for("gift cards");

    office.say("any ideas?").await;
    assert_eq!(ideas(&office).len(), 1, "the agent says it is another one");

    let office = WorkOffice::start(using("propose_idea", json!({ "title": TITLE, "text": TEXT })));
    office.ask_for("gift cards");
    let said = office.say("any ideas?").await;
    assert!(said.contains("feature #1 “gift cards”"), "{said}");
    assert!(ideas(&office).is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn goes_by_a_verdict_said_in_the_chat() {
    let verdict = json!({ "id": 1, "verdict": "reject", "reason": "Too early." });
    let office = WorkOffice::start(using("decide_idea", verdict));
    propose(&office, TITLE, TEXT);

    office.say("no gift cards, it's too early").await;

    let idea = &ideas(&office)[0];
    assert_eq!(idea.state, IdeaState::Rejected);
    assert_eq!(idea.reason.as_deref(), Some("Too early."));
    let said = office.say("no gift cards!").await;
    assert!(said.contains("Idea 1 isn't open."), "{said}");
}

#[tokio::test(flavor = "multi_thread")]
async fn lets_an_agent_share_an_idea_while_it_works() {
    let office = WorkOffice::start(Arc::new(|turn| {
        async move {
            if turn.step() == "review" {
                let idea = json!({ "title": TITLE, "text": TEXT });
                turn.use_thread_tool("share_idea", idea).await;
            }

            play_good_agent(turn).await
        }
        .boxed()
    }));
    office.ask_for("add a wish list");

    office.work_until(|office| office.has_passed(1)).await;

    let ideas = ideas(&office);
    assert_eq!(ideas.len(), 1);
    assert_eq!(ideas[0].words[0].speaker, Speaker::Reviewer);
    assert_eq!(ideas[0].project, "shop");
    assert!(office.told().is_empty(), "an idea pings nobody");
}

#[tokio::test(flavor = "multi_thread")]
async fn makes_the_ticket_before_it_tells_of_it_and_closes_it_when_released() {
    let office = office_with_tickets();
    let id = propose(&office, TITLE, TEXT);
    decide(&office, id, IdeaState::Approved, None);

    office.work_until(|office| ideas(office)[0].is_settled).await;

    let idea = &ideas(&office)[0];
    assert_eq!(idea.words.last().unwrap().text, format!("On it, it's #1 now: {TICKET}"));
    assert_eq!(office.feature(1).ticket.unwrap().url, TICKET);
    let made = &office.github.calls_to(&["issue", "create"])[0];
    assert!(made.contains(&TITLE.to_owned()), "{made:?}");
    assert_eq!(office.state.work.tools.store.features().unwrap().len(), 1);

    office
        .work_until(|office| office.feature(1).state == FeatureState::Passed)
        .await;
    office.pass_time(SIX_HOURS);
    office
        .work_until(|office| office.feature(1).state == FeatureState::Released)
        .await;
    office.github.set_state("MERGED");
    office.pass_time(A_DAY);
    office
        .work_until(|office| office.feature(1).state == FeatureState::Shipped)
        .await;
    let closed = office.github.calls_to(&["issue", "close", "1"]);
    assert_eq!(closed.len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn builds_an_approved_idea_even_when_no_ticket_can_be_made() {
    let office = office_with_tickets();
    office.github.set_down(true);
    let id = propose(&office, TITLE, TEXT);
    decide(&office, id, IdeaState::Approved, None);

    office.work_until(|office| ideas(office)[0].is_settled).await;

    let tries = office.github.calls_to(&["issue", "create", "--title", TITLE]);
    assert_eq!(tries.len(), 3);
    assert!(
        ideas(&office)[0]
            .words
            .last()
            .unwrap()
            .text
            .contains("I couldn't make a ticket")
    );
    assert_eq!(
        office.state.work.tools.store.features().unwrap().len(),
        1,
        "queued once"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn goes_by_a_verdict_while_the_limits_let_nobody_work() {
    let office = office_with_tickets();
    office.claude.set_usage(0.0, 90.0);
    let id = propose(&office, TITLE, TEXT);
    decide(&office, id, IdeaState::Approved, None);
    let asked = propose(&office, "Night look", "Dark colours after sunset.");
    office
        .state
        .work
        .tools
        .ideas
        .comment(asked, "Which colours?", "77")
        .unwrap();

    office.work_until(|office| ideas(office)[0].is_settled).await;
    office.tick().await;

    assert!(!office.claude.steps().contains(&"idea"), "no model is asked");
    assert!(ideas(&office)[1].has_open_comment(), "the comment waits");
}
