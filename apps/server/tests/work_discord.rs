mod support;

use std::sync::Arc;
use std::time::Duration;

use agent_office::settings::discord_settings::DiscordSettings;
use agent_office::work::discord::connection_end::ConnectionEnd;
use agent_office::work::discord::constants::DISCORD_API;
use agent_office::work::discord::coordinator_bot::CoordinatorBot;
use agent_office::work::discord::coordinator_listener::CoordinatorListener;
use agent_office::work::discord::discord_api::DiscordApi;
use agent_office::work::discord::discord_link::DiscordLink;
use agent_office::work::discord::gateway_connection::GatewayConnection;
use agent_office::work::discord::gateway_session::GatewaySession;
use agent_office::work::discord::ideas::idea_board::IdeaBoard;
use agent_office::work::discord::send_error::SendError;
use agent_office::work::messages::attend_messages::attend_messages;
use agent_office::work::owner::owner_note::OwnerNote;
use agent_office::work::tasks::feature_state::FeatureState;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use futures_util::FutureExt;
use serde_json::{Value, json};
use tokio::sync::Notify;

use support::fake_discord::{BOT_TOKEN, FakeDiscord, OWNER, PICTURE};
use support::fake_server::SERVER;
use support::play_good_agent::play_good_agent;
use support::scripted_claude::Script;
use support::until::until;
use support::work_office::{SHOP, WorkOffice};

fn good_agents() -> Script {
    Arc::new(|turn| play_good_agent(turn).boxed())
}

fn settings() -> DiscordSettings {
    DiscordSettings {
        owner_id: OWNER.to_owned(),
        server_id: SERVER.to_owned(),
        coordinator_token: BOT_TOKEN.to_owned(),
    }
}

/// An office that answers at once, without waiting for more messages.
fn quick_office() -> WorkOffice {
    let config = format!("{SHOP}  owner-chat:\n    wait-for-more-seconds: 0\n");

    WorkOffice::start_with(&config, good_agents())
}

fn connect(office: &WorkOffice, discord: &FakeDiscord, settings: DiscordSettings) {
    let work = office.state.work.clone();
    work.tools.chat.join_discord(&settings.server_id);
    let bot = CoordinatorBot::new(reqwest::Client::new(), &discord.address, settings);
    tokio::spawn(attend_messages(work.clone(), office.state.pm.clone()));
    tokio::spawn(async move { bot.run(&work).await });
}

/// Connects, and waits until the office listens.
async fn connect_and_listen(office: &WorkOffice) -> FakeDiscord {
    let discord = FakeDiscord::start().await;
    connect(office, &discord, settings());
    until("it listens", || !discord.introductions().is_empty()).await;
    until("the server is ready", || discord.server().roles.len() == 4).await;
    tokio::time::sleep(Duration::from_millis(200)).await;

    discord
}

fn tell(office: &WorkOffice, note: OwnerNote) {
    office.state.work.tools.tell_owner(note);
}

/// Moves the clock, and lets the office see what is due by then.
async fn pass(office: &WorkOffice, seconds: i64) {
    office.pass_time(seconds);
    office.state.work.tools.noted.notify_one();
    tokio::time::sleep(Duration::from_millis(1200)).await;
}

fn has_sent(discord: &FakeDiscord, text: &str) -> bool {
    discord.sent().iter().any(|(_, sent)| sent.contains(text))
}

fn requests(office: &WorkOffice) -> Vec<String> {
    let features = office.state.work.tools.store.features().unwrap();

    features.into_iter().map(|feature| feature.request).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn takes_tasks_from_the_owner_and_from_nobody_else() {
    let office = quick_office();
    let discord = connect_and_listen(&office).await;
    assert_eq!(discord.introductions()[0]["d"]["intents"], 23_040);

    discord.write("shop: steal the money", json!({ "author": { "id": "43" } }));
    discord.write("shop: a bot's task", json!({ "author": { "id": "44", "bot": true } }));
    discord.write("shop: a webhook's task", json!({ "webhook_id": "9" }));
    discord.write(
        "shop: from a public channel",
        json!({ "guild_id": "1", "channel_id": "8" }),
    );
    discord.write("shop: add a wish list", json!({}));
    until("it answers", || has_sent(&discord, "“add a wish list” is #1 for shop.")).await;

    assert_eq!(requests(&office), ["add a wish list"]);
    assert_eq!(
        discord.sent_directly().len(),
        1,
        "nobody else gets an answer: {:?}",
        discord.sent()
    );
    until("the task has a message", || discord.sent_in("shop").len() == 1).await;
    let body = &discord.sent_bodies()[0];
    assert_eq!(body["allowed_mentions"], json!({ "parse": [] }));
    assert_eq!(body["enforce_nonce"], true);

    discord.write("", json!({}));
    until("it says it can't read", || has_sent(&discord, "I can't open that one")).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn shows_a_tasks_progress_in_the_message_that_took_it() {
    let office = quick_office();
    let discord = connect_and_listen(&office).await;
    discord.write_in("shop", "shop: add a wish list", json!({}));
    until("it answers", || has_sent(&discord, "is #1 for shop.")).await;

    office
        .work_until(|office| office.feature(1).state == FeatureState::Released)
        .await;
    pass(&office, 60).await;
    until("the message shows it", || has_sent(&discord, "✅ Ready for you")).await;
    let sent = discord.sent_in("shop");
    assert_eq!(sent.len(), 1, "an edit, and no new message: {sent:?}");
    assert!(sent[0].contains("Adds a wish list in one step."), "{sent:?}");
    let edits = discord.edits();
    pass(&office, 60).await;
    assert_eq!(discord.edits(), edits, "nothing new is no edit");

    discord.delete_sent();
    office.say("cancel #1").await;
    office
        .state
        .work
        .tools
        .store
        .change_feature(1, |feature| feature.reason = None)
        .unwrap();
    pass(&office, 60).await;
    let sent = discord.sent_in("shop");
    assert!(
        !sent.iter().any(|text| text.contains("Adds a wish list in one step.")),
        "a deleted message stays deleted: {sent:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_everything_at_once_when_the_owner_stopped_writing() {
    let office = WorkOffice::start(good_agents());
    let discord = connect_and_listen(&office).await;

    discord.write("shop: add a wish list", json!({}));
    pass(&office, 9).await;
    assert!(discord.sent_directly().is_empty(), "the owner may go on");
    discord.type_something();
    tokio::time::sleep(Duration::from_millis(200)).await;
    pass(&office, 9).await;
    assert!(discord.sent_directly().is_empty(), "the owner is typing");
    discord.write("status", json!({}));
    tokio::time::sleep(Duration::from_millis(200)).await;
    pass(&office, 10).await;
    until("it answers", || !discord.sent_directly().is_empty()).await;
    pass(&office, 10).await;

    let sent = discord.sent_directly();
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert!(sent[0].contains("“add a wish list” is #1 for shop."), "{sent:?}");
    assert!(sent[0].contains("Claude usage:"), "{sent:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn bundles_what_is_not_urgent_and_sends_the_rest_at_once() {
    let office = quick_office();
    let discord = connect_and_listen(&office).await;
    tell(&office, OwnerNote::news("a", "First."));
    until("the first news go out", || discord.sent_in("general") == ["First."]).await;

    tell(&office, OwnerNote::news("b", "Second."));
    tell(&office, OwnerNote::news("c", "Third, soon outdated."));
    tell(&office, OwnerNote::news("c", "Third."));
    pass(&office, 3500).await;
    assert_eq!(discord.sent().len(), 1, "an hour isn't over: {:?}", discord.sent());
    pass(&office, 100).await;
    until("the rest goes out", || discord.sent().len() == 2).await;
    assert_eq!(discord.sent_in("general")[1], "Second.\nThird.");

    tell(&office, OwnerNote::news("d", "Fourth."));
    tell(&office, OwnerNote::release("e", "A release."));
    until("the release goes out", || has_sent(&discord, "A release.")).await;
    assert!(!has_sent(&discord, "Fourth."));
}

#[tokio::test(flavor = "multi_thread")]
async fn asks_nothing_at_night_and_everything_in_one_list_in_the_morning() {
    let office = quick_office();
    let discord = connect_and_listen(&office).await;
    pass(&office, 12 * 60 * 60).await;

    tell(&office, OwnerNote::question("a", "Red or blue?"));
    tell(&office, OwnerNote::question("b", "Big or small?"));
    pass(&office, 60).await;
    assert!(discord.sent().is_empty(), "it is night: {:?}", discord.sent());
    discord.write_in("general", "status", json!({}));
    until("an answer goes out at night", || discord.sent().len() == 1).await;
    assert!(!has_sent(&discord, "Red or blue?"));

    pass(&office, 9 * 60 * 60).await;
    until("the questions go out", || discord.sent().len() == 2).await;
    assert_eq!(
        discord.sent_in("general")[1],
        "<@42> I need you for 2 things:\n1. Red or blue?\n2. Big or small?"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn sends_a_message_once_when_discords_answer_is_lost() {
    let office = quick_office();
    let discord = connect_and_listen(&office).await;
    discord.lose_answers(true);
    tell(&office, OwnerNote::question("a", "Red or blue?"));
    until("it was sent", || !discord.sent().is_empty()).await;
    discord.lose_answers(false);

    tell(&office, OwnerNote::question("b", "Big or small?"));
    until("the next goes out", || has_sent(&discord, "Big or small?")).await;

    assert_eq!(
        discord.sent_in("general"),
        ["<@42> Red or blue?", "<@42> Big or small?"]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn works_on_while_discord_is_down_and_sums_up_afterwards() {
    let office = quick_office();
    let discord = connect_and_listen(&office).await;

    discord.go_down();
    tokio::time::sleep(Duration::from_millis(200)).await;
    office.ask_for("Add a wish list");
    office.work_until(|office| office.has_passed(1)).await;
    tell(&office, OwnerNote::question("a", "Red or blue?"));
    tell(&office, OwnerNote::news("b", "The last word."));
    discord.write_in("general", "shop: written meanwhile", json!({}));
    office.pass_time(120);
    assert!(discord.sent_in("general").is_empty());

    discord.come_back();
    until("it sums up", || has_sent(&discord, "The last word.")).await;

    let sent = discord.sent_in("general");
    assert_eq!(sent.len(), 1, "one summary: {sent:?}");
    assert!(sent[0].starts_with("<@42> I was offline for a bit."), "{sent:?}");
    assert!(sent[0].contains("“written meanwhile” is #2 for shop."), "{sent:?}");
    assert!(sent[0].contains("Red or blue?"), "{sent:?}");
    assert_eq!(requests(&office)[1], "written meanwhile");
}

#[tokio::test(flavor = "multi_thread")]
async fn catches_up_when_discord_forgot_the_session() {
    let office = quick_office();
    let discord = connect_and_listen(&office).await;

    discord.forget_sessions();
    discord.go_down();
    for number in 0..120 {
        discord.write(&format!("shop: task {number}"), json!({}));
    }
    discord.write("shop: not the owner's", json!({ "author": { "id": "43" } }));
    discord.come_back();
    until("everything is taken", || requests(&office).len() == 120).await;

    assert_eq!(requests(&office)[119], "task 119");
    let operations: Vec<Value> = discord.introductions().iter().map(|sent| sent["op"].clone()).collect();
    assert_eq!(operations, [json!(2), json!(6), json!(2)]);
}

#[tokio::test(flavor = "multi_thread")]
async fn shows_one_conversation_on_both_screens() {
    let office = quick_office();
    let discord = connect_and_listen(&office).await;
    office.state.superadmin.claim("boss").unwrap();

    discord.write_in("general", "shop: add a wish list", json!({}));
    until("it answers", || has_sent(&discord, "is #1 for shop.")).await;
    let chat = office.chat();
    assert_eq!(chat.len(), 2, "{chat:?}");
    assert_eq!(chat[0], ("founder-boss".to_owned(), "shop: add a wish list".to_owned()));
    assert_eq!(
        chat[1],
        ("pm-coordinator".to_owned(), discord.sent_in("general")[0].clone())
    );

    let message = serde_json::from_value(json!({ "text": "status" })).unwrap();
    office.state.chat.send("founder-boss", &message).unwrap();
    until("Discord shows it", || discord.sent_in("general").len() == 2).await;
    pass(&office, 60).await;

    let chat = office.chat();
    assert_eq!(chat.len(), 4, "no echo: {chat:?}");
    assert_eq!(chat[2], ("founder-boss".to_owned(), "status".to_owned()));
    assert_eq!(discord.sent_in("general")[1], format!("> status\n{}", chat[3].1));
    let sent = discord.sent_with("general");
    assert_eq!(sent[1]["flags"], 4 | 4096, "it makes no sound");
}

#[tokio::test(flavor = "multi_thread")]
async fn shows_the_owners_pictures_on_both_screens() {
    let config = format!("{SHOP}  owner-chat:\n    wait-for-more-seconds: 0\n");
    let coordinator: Script = Arc::new(|_| async { Some(json!("The button is too small.")) }.boxed());
    let office = WorkOffice::start_with(&config, coordinator);
    office.state.pm.start();
    let discord = connect_and_listen(&office).await;
    let files = [
        discord.attach("screen.png"),
        discord.attach("plan.pdf"),
        discord.attach("old.gone"),
    ];

    discord.write_in("general", "What is wrong here?", json!({ "attachments": files }));
    until("it answers", || discord.sent().len() == 1).await;

    let images = office.chat_images();
    assert_eq!(images.len(), 1);
    let kept = office.state.work.tools.chat.images.read(&images[0]).unwrap();
    assert_eq!(kept.bytes, PICTURE);
    assert_eq!(
        office.chat()[0].1,
        "What is wrong here?\n[I sent this too, but you can't open it: plan.pdf, old.gone]"
    );

    let message = json!({ "text": "", "images": [{ "mediaType": "image/png", "data": STANDARD.encode(PICTURE) }] });
    let message = serde_json::from_value(message).unwrap();
    office.state.superadmin.claim("boss").unwrap();
    office.state.chat.send("founder-boss", &message).unwrap();
    until("Discord shows it", || discord.sent().len() == 2).await;

    let sent = &discord.sent_bodies()[1];
    assert!(
        sent["content"].as_str().unwrap().starts_with("> (a picture)\n"),
        "{sent}"
    );
    assert_eq!(sent["attachments"], json!([{ "id": 0, "filename": "picture-1.png" }]));
    assert_eq!(sent["files"], json!([String::from_utf8_lossy(PICTURE)]));
    assert_eq!(sent["flags"], 4 | 4096);

    discord.write("", json!({ "attachments": [discord.attach("talk.ogg")] }));
    until("it says so", || has_sent(&discord, "I can't open that one")).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn is_shown_typing_while_it_waits_for_the_owner_to_finish() {
    let office = WorkOffice::start(good_agents());
    let discord = connect_and_listen(&office).await;
    discord.write("status", json!({}));
    until("it types", || discord.typed() == 1).await;
    assert!(discord.sent().is_empty(), "the owner may go on");

    pass(&office, 10).await;
    until("it answers", || discord.sent().len() == 1).await;
    tokio::time::sleep(Duration::from_secs(9)).await;
    assert_eq!(discord.typed(), 1, "nothing more is coming");
}

#[tokio::test(flavor = "multi_thread")]
async fn is_shown_typing_only_while_an_answer_takes_long() {
    let office = quick_office();
    let discord = connect_and_listen(&office).await;
    discord.write("status", json!({}));
    until("it answers", || discord.sent().len() == 1).await;
    tokio::time::sleep(Duration::from_millis(1200)).await;
    assert_eq!(discord.typed(), 0);

    let answering = office.state.work.tools.presence.answer();
    until("it types", || discord.typed() == 1).await;
    drop(answering);
}

#[tokio::test(flavor = "multi_thread")]
async fn talks_on_in_the_office_while_discord_is_down_and_catches_up_in_one_message() {
    let office = quick_office();
    let discord = connect_and_listen(&office).await;
    office.state.superadmin.claim("boss").unwrap();
    discord.go_down();
    tokio::time::sleep(Duration::from_millis(200)).await;

    for (text, count) in [("shop: add a wish list", 2), ("status", 4)] {
        let message = serde_json::from_value(json!({ "text": text })).unwrap();
        office.state.chat.send("founder-boss", &message).unwrap();
        until("the office answers", || office.chat().len() == count).await;
    }
    office.pass_time(60);
    discord.come_back();
    until("Discord catches up", || !discord.sent_in("general").is_empty()).await;
    pass(&office, 60).await;

    let sent = discord.sent_in("general");
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert!(sent[0].contains("> shop: add a wish list\n"), "{sent:?}");
    assert!(sent[0].contains("> status\n"), "{sent:?}");
    assert_eq!(office.chat().len(), 4);
}

#[tokio::test(flavor = "multi_thread")]
async fn connects_again_when_discord_stops_answering_its_heartbeats() {
    let office = quick_office();
    let discord = FakeDiscord::start().await;
    connect(&office, &discord, settings());
    until("it beats", || discord.heartbeats() > 2).await;
    assert_eq!(discord.introductions().len(), 1);

    discord.stop_acknowledging(true);
    until("it connects again", || discord.introductions().len() > 1).await;
    discord.stop_acknowledging(false);

    discord.write("status", json!({}));
    until("it answers", || has_sent(&discord, "shop: nothing to do")).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn gives_up_on_a_wrong_token_without_stopping_the_office_or_showing_it() {
    let office = WorkOffice::start(good_agents());
    let discord = FakeDiscord::start().await;
    connect(
        &office,
        &discord,
        DiscordSettings {
            coordinator_token: "wrong".to_owned(),
            ..settings()
        },
    );

    office.ask_for("Add a wish list");
    office.work_until(|office| office.has_passed(1)).await;

    tell(&office, OwnerNote::question("a", "Red or blue?"));
    pass(&office, 60).await;

    assert!(discord.sent().is_empty());
    assert_eq!(office.told(), ["Red or blue?"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn never_sends_its_token_and_offers_what_is_too_long() {
    let office = quick_office();
    let discord = FakeDiscord::start().await;
    tell(&office, OwnerNote::news("a", "Told before the office was connected."));
    let long = format!("{}\nit printed {BOT_TOKEN}", "a line of words\n".repeat(100));
    tell(&office, OwnerNote::question("b", long));
    office.pass_time(60);
    connect(&office, &discord, settings());
    until("the start is sent", || !discord.sent().is_empty()).await;
    until("the server is ready", || discord.server().roles.len() == 4).await;

    let sent = discord.sent_in("general");
    assert!(discord.sent_directly().is_empty(), "it waits for the channels");
    assert!(sent[0].starts_with("<@42> I was offline for a bit."), "{sent:?}");
    assert!(sent[0].ends_with("Say “details” if you want it."), "{sent:?}");
    assert!(sent[0].chars().count() <= 1006);
    discord.write_in("general", "details", json!({}));
    until("the rest is sent", || has_sent(&discord, "it printed [hidden]")).await;

    assert!(has_sent(&discord, "Told before the office was connected."));
    assert!(!has_sent(&discord, BOT_TOKEN));
    assert_eq!(discord.sent().len(), 2);
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "asks the real Discord, with a token it doesn't know"]
async fn is_understood_by_the_real_discord() {
    let office = WorkOffice::start(good_agents());
    let api = DiscordApi::new(reqwest::Client::new(), DISCORD_API, settings());
    let link = DiscordLink::default();
    let heard = Notify::new();
    let listener = CoordinatorListener {
        work: &office.state.work,
        api: &api,
        link: &link,
        heard: &heard,
        board: &IdeaBoard::default(),
    };
    let mut session = Some(GatewaySession {
        id: "0123456789abcdef0123456789abcdef".to_owned(),
        resume_url: "wss://gateway.discord.gg".to_owned(),
        sequence: Some(1),
    });

    let connection = GatewayConnection::open(&api.client, &listener, &mut session)
        .await
        .unwrap();
    let resumed = connection.listen().await;
    let mut session = None;
    let refused = api.client.gateway_url().await;
    let connection = GatewayConnection::open(&api.client, &listener, &mut session).await;

    println!("resuming: {resumed:?}\nasking for the gateway: {refused:?}");
    assert!(matches!(
        resumed,
        Ok(ConnectionEnd::GiveUp(_) | ConnectionEnd::StartAnew)
    ));
    assert!(matches!(refused, Err(SendError::Forbidden(_))));
    assert!(connection.is_err());
}
