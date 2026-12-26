mod support;

use std::sync::Arc;
use std::time::Duration;

use agent_office::settings::discord_settings::DiscordSettings;
use agent_office::work::discord::coordinator_bot::CoordinatorBot;
use agent_office::work::discord::manager_bot::ManagerBot;
use agent_office::work::talk::question::Question;
use agent_office::work::talk::speaker::Speaker;
use agent_office::work::talk::talk_message::TalkMessage;
use futures_util::FutureExt;
use serde_json::{Value, json};
use tokio::task::JoinHandle;

use support::fake_discord::{BOT_TOKEN, FakeDiscord, Hidden, MANAGER_TOKEN, OWNER};
use support::fake_server::{COORDINATOR_ID, SERVER};
use support::play_good_agent::play_good_agent;
use support::until::until;
use support::work_office::WorkOffice;

const QUESTION: &str = "Should a wish without a title be kept?";

fn office() -> WorkOffice {
    WorkOffice::start(Arc::new(|turn| play_good_agent(turn).boxed()))
}

fn connect(office: &WorkOffice, discord: &FakeDiscord) -> JoinHandle<()> {
    let settings = DiscordSettings {
        owner_id: OWNER.to_owned(),
        server_id: SERVER.to_owned(),
        coordinator_token: BOT_TOKEN.to_owned(),
        manager_token: MANAGER_TOKEN.to_owned(),
    };
    let manager = ManagerBot::new(reqwest::Client::new(), &discord.address, &settings);
    let coordinator = CoordinatorBot::new(reqwest::Client::new(), &discord.address, settings);
    let work = office.state.work.clone();
    work.tools.chat.join_discord();

    tokio::spawn(async move {
        tokio::join!(manager.run(&work), coordinator.run(&work));
    })
}

fn say(office: &WorkOffice, message: TalkMessage) {
    office.state.work.tools.talk.say(message, false).unwrap();
}

fn ask(office: &WorkOffice, feature: i64) -> Question {
    let question = Question::new(feature, 1, Speaker::Builder, QUESTION);

    office
        .state
        .work
        .tools
        .talk
        .ask(question, Some(Speaker::Reviewer))
        .unwrap()
}

fn question(office: &WorkOffice, id: i64) -> Question {
    office.state.work.tools.talk.store.question(id).unwrap().unwrap()
}

fn incoming(office: &WorkOffice) -> Vec<String> {
    let messages = office.state.work.tools.store.incoming().unwrap();

    messages.into_iter().map(|message| message.text).collect()
}

/// The threads there are, once there is one.
async fn thread(discord: &FakeDiscord) -> String {
    until("there is a thread", || !discord.server().threads.is_empty()).await;

    discord.server().threads[0]["id"].as_str().unwrap().to_owned()
}

async fn wait_for_words(discord: &FakeDiscord, thread: &str, count: usize) {
    until("the words are there", || discord.words_in(thread).len() >= count).await;
}

fn is_heard(office: &WorkOffice, feature: i64, text: &str) -> bool {
    office
        .thread(feature)
        .iter()
        .any(|(speaker, said)| *speaker == "owner" && said == text)
}

/// Long enough for everything that is on its way to arrive.
async fn settle() {
    tokio::time::sleep(Duration::from_millis(400)).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn shows_each_word_once_under_its_speakers_name() {
    let office = office();
    let discord = FakeDiscord::start().await;
    connect(&office, &discord);
    let first = office.ask_for("add a wish list");
    ask(&office, first);
    say(&office, TalkMessage::new(first, Speaker::Reviewer, "Keep it."));
    let second = office.ask_for("add gift cards");
    say(&office, TalkMessage::new(second, Speaker::Coordinator, "Small one."));

    until("both have a thread", || discord.server().threads.len() == 2).await;
    let id = thread(&discord).await;
    wait_for_words(&discord, &id, 2).await;
    settle().await;

    let role = {
        let server = discord.server();
        let names: Vec<_> = server.threads.iter().map(|thread| thread["name"].clone()).collect();
        assert_eq!(names, ["#1 add a wish list", "#2 add gift cards"]);
        let tasks = server
            .channels
            .iter()
            .find(|channel| channel["name"] == "tasks")
            .unwrap();
        assert_eq!(server.threads[0]["parent_id"], tasks["id"]);
        let role = server.roles.iter().find(|role| role["name"] == "Reviewer").unwrap();
        role["id"].as_str().unwrap().to_owned()
    };
    assert_eq!(
        discord.words_in(&id),
        [
            ("Builder".to_owned(), format!("<@&{role}> {QUESTION}")),
            ("Reviewer".to_owned(), "Keep it.".to_owned())
        ]
    );
    for message in discord.messages_in(&id) {
        assert_eq!(message["allowed_mentions"], json!({ "parse": [] }));
        assert_eq!(message["flags"], 4100, "no sound and no previews");
    }
    assert_eq!(office.thread(first).len(), 2, "nothing comes back as an echo");
    assert!(discord.sent().is_empty(), "the owner gets no direct message");
}

#[tokio::test(flavor = "multi_thread")]
async fn repeats_nothing_when_answers_get_lost_or_the_office_restarts() {
    let mut office = office();
    let discord = FakeDiscord::start().await;
    let feature = office.ask_for("add a wish list");
    say(&office, TalkMessage::new(feature, Speaker::Builder, "One."));
    let bots = connect(&office, &discord);
    let id = thread(&discord).await;
    wait_for_words(&discord, &id, 1).await;

    discord.lose_answers(true);
    say(&office, TalkMessage::new(feature, Speaker::Builder, "Two."));
    let other = office.ask_for("add gift cards");
    wait_for_words(&discord, &id, 2).await;
    settle().await;
    bots.abort();
    office.restart().await;
    say(&office, TalkMessage::new(feature, Speaker::Builder, "Three."));
    say(&office, TalkMessage::new(other, Speaker::Builder, "Another."));
    discord.lose_answers(false);
    let bots = connect(&office, &discord);
    until("the other thread is there", || discord.server().threads.len() == 2).await;
    settle().await;

    let texts: Vec<_> = discord.words_in(&id).into_iter().map(|(_, text)| text).collect();
    assert_eq!(texts, ["One.", "Two.", "Three."]);

    bots.abort();
    discord.lose_answers(true);
    let last = office.ask_for("add coupons");
    say(&office, TalkMessage::new(last, Speaker::Builder, "Here."));
    let bots = connect(&office, &discord);
    until("a third thread is made", || discord.server().threads.len() == 3).await;
    settle().await;
    bots.abort();
    discord.lose_answers(false);
    connect(&office, &discord);
    let third = discord.server().threads[2]["id"].as_str().unwrap().to_owned();
    wait_for_words(&discord, &third, 1).await;
    settle().await;
    assert_eq!(discord.server().threads.len(), 3, "the thread is found again");
}

#[tokio::test(flavor = "multi_thread")]
async fn goes_on_when_the_owner_deletes_a_thread_or_the_webhook() {
    let office = office();
    let discord = FakeDiscord::start().await;
    connect(&office, &discord);
    let first = office.ask_for("add a wish list");
    say(&office, TalkMessage::new(first, Speaker::Builder, "One."));
    let id = thread(&discord).await;
    wait_for_words(&discord, &id, 1).await;

    discord.server().webhooks.clear();
    say(&office, TalkMessage::new(first, Speaker::Builder, "Two."));
    wait_for_words(&discord, &id, 2).await;

    discord.server().threads.clear();
    say(&office, TalkMessage::new(first, Speaker::Builder, "Three."));
    let second = office.ask_for("add gift cards");
    say(&office, TalkMessage::new(second, Speaker::Builder, "Hello."));
    let other = thread(&discord).await;
    wait_for_words(&discord, &other, 1).await;
    assert_eq!(
        discord.words_in(&other),
        [("Builder".to_owned(), "Hello.".to_owned())],
        "a deleted thread stays deleted"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn takes_the_owners_word_in_a_thread_as_the_last_one() {
    let office = office();
    let discord = FakeDiscord::start().await;
    connect(&office, &discord);
    let feature = office.ask_for("add a wish list");
    office.work_until(|office| !office.tasks().is_empty()).await;
    let asked = ask(&office, feature);
    let id = thread(&discord).await;
    until("the question is there", || {
        discord.words_in(&id).iter().any(|(_, text)| text.contains(QUESTION))
    })
    .await;

    discord.write_in_thread(&id, "Drop them.", json!({ "author": { "id": "43" } }));
    discord.write_in_thread(&id, "why would we?", json!({}));
    until("the asker is asked back", || {
        is_heard(&office, feature, "why would we?")
    })
    .await;
    assert!(question(&office, asked.id).is_open(), "a question settles nothing");
    assert!(question(&office, asked.id).is_ready(), "the asker has its turn");

    discord.write_in_thread(&id, "Keep them.", json!({}));
    until("it is settled", || !question(&office, asked.id).is_open()).await;
    settle().await;

    let decisions = office.feature(feature).decisions;
    assert!(decisions.iter().any(|decision| decision.decision == "Keep them."));
    assert!(!is_heard(&office, feature, "Drop them."), "only the owner counts");
    let own: Vec<_> = discord
        .words_in(&id)
        .into_iter()
        .filter(|(_, text)| text == "Keep them.")
        .collect();
    assert_eq!(own.len(), 1, "no echo");
    assert!(incoming(&office).is_empty(), "nobody has to answer");
}

#[tokio::test(flavor = "multi_thread")]
async fn hands_a_word_to_whom_it_is_said() {
    let office = office();
    let discord = FakeDiscord::start().await;
    connect(&office, &discord);
    let feature = office.ask_for("add a wish list");
    say(&office, TalkMessage::new(feature, Speaker::Builder, "I start."));
    let id = thread(&discord).await;
    wait_for_words(&discord, &id, 1).await;
    let role = discord.server().roles[2]["id"].as_str().unwrap().to_owned();
    let builders = discord.messages_in(&id)[0]["id"].clone();
    let due = |text: &str| {
        let messages = office.state.work.tools.talk.store.due_messages().unwrap();
        messages.into_iter().find(|message| message.text == text)
    };

    discord.write_in_thread(&id, &format!("<@&{role}> look at the names"), json!({}));
    until("the reviewer has a turn", || {
        due("@reviewer look at the names").is_some()
    })
    .await;
    assert_eq!(due("@reviewer look at the names").unwrap().to, Some(Speaker::Reviewer));
    discord.write_in_thread(
        &id,
        "nice",
        json!({ "type": 19, "message_reference": { "message_id": builders } }),
    );
    until("the builder has a turn", || due("nice").is_some()).await;
    assert_eq!(due("nice").unwrap().to, Some(Speaker::Builder));
    assert!(incoming(&office).is_empty());

    discord.write_in_thread(&id, "make it the first one", json!({}));
    until("the coordinator gets it", || !incoming(&office).is_empty()).await;
    assert_eq!(
        incoming(&office),
        ["In the thread of #1 “add a wish list”: make it the first one"]
    );
    assert!(due("make it the first one").is_none());
    let mention = json!({ "mentions": [{ "id": COORDINATOR_ID, "bot": true }] });
    discord.write_in_thread(&id, &format!("<@{COORDINATOR_ID}> is it far?"), mention);
    until("the coordinator gets that too", || incoming(&office).len() == 2).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn reads_words_the_gateway_hides_and_says_when_it_cannot() {
    let office = office();
    let discord = FakeDiscord::start().await;
    connect(&office, &discord);
    let feature = office.ask_for("add a wish list");
    say(&office, TalkMessage::new(feature, Speaker::Builder, "I start."));
    let id = thread(&discord).await;
    wait_for_words(&discord, &id, 1).await;

    discord.hide_text(Hidden::InTheGateway);
    discord.write_in_thread(&id, "blue, please", json!({}));
    until("it is read", || is_heard(&office, feature, "blue, please")).await;

    office.told();
    discord.hide_text(Hidden::Everywhere);
    discord.write_in_thread(&id, "or green", json!({}));
    discord.write_in_thread(&id, "no, red", json!({}));
    settle().await;
    settle().await;
    let told = office.told();
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].contains("Message Content Intent"), "{told:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn catches_up_with_what_was_written_while_it_was_away() {
    let office = office();
    let discord = FakeDiscord::start().await;
    let bots = connect(&office, &discord);
    let feature = office.ask_for("add a wish list");
    say(&office, TalkMessage::new(feature, Speaker::Builder, "I start."));
    let id = thread(&discord).await;
    wait_for_words(&discord, &id, 1).await;
    discord.write_in_thread(&id, "seen already", json!({}));
    until("it is heard", || is_heard(&office, feature, "seen already")).await;
    bots.abort();

    discord.write_in_thread(&id, "written meanwhile", json!({}));
    discord.write_in_thread(&id, "somebody else's", json!({ "author": { "id": "43" } }));
    connect(&office, &discord);
    until("it is heard", || is_heard(&office, feature, "written meanwhile")).await;
    settle().await;

    let words: Vec<Value> = office
        .thread(feature)
        .into_iter()
        .filter(|(speaker, _)| *speaker == "owner")
        .map(|(_, text)| json!(text))
        .collect();
    assert_eq!(words, ["seen already", "written meanwhile"]);
}
