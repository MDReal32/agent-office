mod support;

use std::sync::Arc;
use std::time::Duration;

use agent_office::work::messages::attend_messages::attend_messages;
use agent_office::work::owner::owner_note::OwnerNote;
use agent_office::work::talk::speaker::Speaker;
use agent_office::work::talk::talk_message::TalkMessage;
use futures_util::FutureExt;
use serde_json::{Value, json};
use tokio::task::JoinHandle;

use support::connect_bot::connect_bot;
use support::fake_discord::{FakeDiscord, Hidden, OWNER};
use support::fake_server::BOT_ID;
use support::play_good_agent::play_good_agent;
use support::scripted_claude::Script;
use support::scripted_turn::ScriptedTurn;
use support::until::until;
use support::work_office::{SHOP_AND_BLOG, WorkOffice};

const SILENT: u64 = 4 | 4096;

/// An office with two projects that answers at once, whose coordinator says what it was told.
fn office() -> WorkOffice {
    let config = format!("{SHOP_AND_BLOG}  owner-chat:\n    wait-for-more-seconds: 0\n");
    let script: Script = Arc::new(|turn: ScriptedTurn| {
        async move {
            if turn.is_for_the_coordinator() {
                return Some(json!(format!("I heard: {}", turn.prompt)));
            }

            play_good_agent(turn).await
        }
        .boxed()
    });
    let office = WorkOffice::start_with(&config, script);
    office.state.pm.start();
    tokio::spawn(attend_messages(office.state.work.clone(), office.state.pm.clone()));

    office
}

async fn connect(office: &WorkOffice, discord: &FakeDiscord) -> JoinHandle<()> {
    let known = discord.introductions().len();
    let bot = connect_bot(office, discord);
    until("the server is ready", || discord.server().roles.len() == 4).await;
    until("it listens", || discord.introductions().len() > known).await;
    settle().await;

    bot
}

/// Long enough for everything that is on its way to arrive.
async fn settle() {
    tokio::time::sleep(Duration::from_millis(400)).await;
}

fn has(discord: &FakeDiscord, channel: &str, text: &str) -> bool {
    discord.sent_in(channel).iter().any(|sent| sent.contains(text))
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_a_task_in_its_projects_channel_and_shows_its_progress_and_thread_there() {
    let office = office();
    let discord = FakeDiscord::start().await;
    connect(&office, &discord).await;

    discord.write_in("shop", "shop: add a wish list", json!({}));
    until("it answers", || {
        has(&discord, "shop", "“add a wish list” is #1 for shop.")
    })
    .await;
    let say = |text: &str| {
        let word = TalkMessage::new(1, Speaker::Builder, text);
        office.state.work.tools.talk.say(word, false).unwrap();
    };
    say("I start.");
    until("the thread is there", || !discord.server().threads.is_empty()).await;

    office.work_until(|office| !office.tasks().is_empty()).await;
    office.pass_time(60);
    office.state.work.tools.outgoing.notify_one();
    until("the way is shown", || {
        has(&discord, "shop", "→ testing → ready for you")
    })
    .await;
    office.work_until(|office| office.has_passed(1)).await;
    office.pass_time(60);
    office.state.work.tools.outgoing.notify_one();
    until("it is done", || has(&discord, "shop", "✅ Done")).await;

    let messages = discord.sent_with("shop");
    assert_eq!(messages.len(), 1, "one message for the task: {messages:?}");
    assert_eq!(messages[0]["flags"], SILENT);
    assert!(
        messages[0]["content"]
            .as_str()
            .unwrap()
            .contains("Adds a wish list in one step.")
    );
    {
        let server = discord.server();
        assert_eq!(server.threads.len(), 1);
        assert_eq!(server.threads[0]["id"], messages[0]["id"], "it is under the message");
        assert_eq!(server.threads[0]["name"], "#1 add a wish list");
    }
    assert!(discord.sent_in("general").is_empty() && discord.sent_in("blog").is_empty());
    assert!(discord.sent_directly().is_empty());

    say("One more word.");
    let thread = messages[0]["id"].as_str().unwrap();
    until("it is said", || {
        discord
            .words_in(thread)
            .iter()
            .any(|(_, said)| said == "One more word.")
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_where_it_was_asked_and_gives_the_task_a_message_in_its_project() {
    let office = office();
    let discord = FakeDiscord::start().await;
    connect(&office, &discord).await;

    discord.write_in("general", "blog: write about spring", json!({}));
    until("it answers", || has(&discord, "general", "is #1 for blog.")).await;
    until("the task is shown", || {
        has(&discord, "blog", "**#1 write about spring**")
    })
    .await;
    discord.write("shop: add a wish list", json!({}));
    until("the other task is shown", || {
        has(&discord, "shop", "**#2 add a wish list**")
    })
    .await;
    settle().await;

    assert_eq!(discord.sent_in("general").len(), 1);
    assert_eq!(discord.sent_in("blog").len(), 1);
    assert_eq!(discord.sent_in("shop").len(), 1);
    assert_eq!(discord.sent_directly().len(), 1, "a direct message is answered there");
}

#[tokio::test(flavor = "multi_thread")]
async fn takes_what_is_written_in_a_projects_channel_for_that_project() {
    let office = office();
    let discord = FakeDiscord::start().await;
    connect(&office, &discord).await;

    discord.write_in("shop", "status", json!({}));
    until("it answers", || has(&discord, "shop", "shop: nothing to do")).await;
    assert!(!has(&discord, "shop", "blog"), "{:?}", discord.sent_in("shop"));
    discord.write_in("shop", "pause", json!({}));
    until("it stops there", || discord.sent_in("shop").len() == 2).await;
    let queues = office.state.work.project_queues().unwrap();
    assert!(queues.is_paused("shop") && !queues.is_paused("blog"));
    assert!(!office.state.work.is_paused().unwrap());

    discord.write_in("blog", "how is the design?", json!({}));
    until("the coordinator knows", || {
        has(&discord, "blog", "I heard: [blog] how is the design?")
    })
    .await;
    discord.write_in("general", "and in general?", json!({}));
    until("the coordinator hears it", || {
        has(&discord, "general", "I heard: and in general?")
    })
    .await;
    discord.write_in("general", "not the owner's", json!({ "author": { "id": "43" } }));
    settle().await;
    assert_eq!(discord.sent_in("general").len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn knows_the_task_whose_message_is_replied_to_and_hears_its_own_name() {
    let office = office();
    let discord = FakeDiscord::start().await;
    connect(&office, &discord).await;
    office.ask_in("shop", "add a wish list");
    until("the task is shown", || !discord.sent_in("shop").is_empty()).await;

    let card = discord.sent_with("shop")[0]["id"].clone();
    let reply = json!({ "type": 19, "message_reference": { "message_id": card } });
    discord.write_in("shop", "make it blue", reply);
    let heard = "I heard: [shop] About #1 “add a wish list”: make it blue";
    until("the coordinator knows", || has(&discord, "shop", heard)).await;

    let call = json!({ "mentions": [{ "id": BOT_ID, "bot": true }] });
    discord.write_in("shop", &format!("<@{BOT_ID}> status"), call);
    until("it is a plain command", || has(&discord, "shop", "Claude usage:")).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn makes_a_sound_only_for_what_needs_the_owner() {
    let office = office();
    let discord = FakeDiscord::start().await;
    connect(&office, &discord).await;
    let tell = |note: OwnerNote| office.state.work.tools.tell_owner(note);

    tell(OwnerNote::question("a", "Red or blue?").about("shop"));
    tell(OwnerNote::release("b", "The release is ready.").about("blog"));
    tell(OwnerNote::news("c", "Our limit is used up."));
    until("all are told", || {
        ["shop", "blog", "general"]
            .iter()
            .all(|channel| discord.sent_in(channel).len() == 1)
    })
    .await;

    for (channel, text) in [("shop", "Red or blue?"), ("blog", "The release is ready.")] {
        let message = &discord.sent_with(channel)[0];
        assert_eq!(message["content"], format!("<@{OWNER}> {text}"));
        assert_eq!(message["allowed_mentions"], json!({ "parse": [], "users": [OWNER] }));
        assert_eq!(message["flags"], 4);
    }
    let news = &discord.sent_with("general")[0];
    assert_eq!(news["content"], "Our limit is used up.");
    assert_eq!(news["allowed_mentions"], json!({ "parse": [] }));
    assert_eq!(news["flags"], SILENT);
    assert!(discord.sent_directly().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn catches_up_with_the_channels_and_leaves_what_was_there_before() {
    let mut office = office();
    let discord = FakeDiscord::start().await;
    discord.server().channels = vec![json!({ "id": "1", "name": "general", "type": 0 })];
    discord.write_in("general", "shop: written before the office", json!({ "id": "5" }));
    let bot = connect(&office, &discord).await;
    bot.abort();

    discord.write_in("shop", "shop: written meanwhile", json!({}));
    discord.write_in("blog", "pause", json!({}));
    office.restart().await;
    tokio::spawn(attend_messages(office.state.work.clone(), office.state.pm.clone()));
    connect(&office, &discord).await;
    until("both are heard", || {
        has(&discord, "shop", "“written meanwhile” is #1") && !discord.sent_in("blog").is_empty()
    })
    .await;

    assert_eq!(office.state.work.tools.store.features().unwrap().len(), 1);
    assert!(discord.sent_in("general").is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn says_so_in_the_channel_when_discord_hides_what_was_written() {
    let office = office();
    let discord = FakeDiscord::start().await;
    connect(&office, &discord).await;

    discord.hide_text(Hidden::InTheGateway);
    discord.write_in("shop", "status", json!({}));
    until("it is read all the same", || has(&discord, "shop", "Claude usage:")).await;
    discord.hide_text(Hidden::Everywhere);
    discord.write_in("blog", "status", json!({}));
    until("it says so", || has(&discord, "blog", "Message Content Intent")).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn types_and_waits_where_the_owner_writes() {
    let office = office();
    let discord = FakeDiscord::start().await;
    connect(&office, &discord).await;
    let presence = &office.state.work.tools.presence;
    office.pass_time(60);
    let now = office.state.work.tools.clock.now();
    assert!(presence.is_quiet(now, 10));
    discord.type_in("shop");
    until("it sees the owner typing", || !presence.is_quiet(now, 10)).await;

    let answering = presence.answer();
    discord.write_in("shop", "how is the design?", json!({}));
    let shop = discord.channel_id("shop");
    until("it types there", || discord.typed_in().contains(&shop)).await;
    drop(answering);
}

#[tokio::test(flavor = "multi_thread")]
async fn goes_on_elsewhere_when_the_owner_deletes_a_channel_or_a_tasks_message() {
    let office = office();
    let discord = FakeDiscord::start().await;
    connect(&office, &discord).await;
    office.ask_in("shop", "add a wish list");
    until("the task is shown", || !discord.sent_in("shop").is_empty()).await;
    discord.delete_sent();
    let word = TalkMessage::new(1, Speaker::Builder, "Anybody here?");
    office.state.work.tools.talk.say(word, false).unwrap();
    settle().await;
    assert!(discord.sent_in("shop").is_empty(), "a deleted message stays deleted");

    let is_shop = |channel: &Value| channel["name"] == "shop";
    discord.server().channels.retain(|channel| !is_shop(channel));
    let question = OwnerNote::question("a", "Red or blue?").about("shop");
    office.state.work.tools.tell_owner(question);
    until("it asks in the office's channel", || {
        has(&discord, "general", "Red or blue?")
    })
    .await;
}
