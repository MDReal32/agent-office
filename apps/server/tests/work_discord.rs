mod support;

use std::sync::Arc;
use std::time::{Duration, Instant};

use agent_office::work::discord::connection_end::ConnectionEnd;
use agent_office::work::discord::constants::DISCORD_API;
use agent_office::work::discord::discord_api::DiscordApi;
use agent_office::work::discord::discord_messenger::DiscordMessenger;
use agent_office::work::discord::discord_settings::DiscordSettings;
use agent_office::work::discord::gateway_connection::GatewayConnection;
use agent_office::work::discord::gateway_session::GatewaySession;
use agent_office::work::messages::attend_messages::attend_messages;
use agent_office::work::messages::attend_messenger::attend_messenger;
use agent_office::work::messages::send_error::SendError;
use futures_util::FutureExt;
use serde_json::{Value, json};
use tokio::sync::OnceCell;

use support::fake_discord::{BOT_TOKEN, DIRECT_CHANNEL, FakeDiscord, OWNER};
use support::play_good_agent::play_good_agent;
use support::scripted_claude::Script;
use support::work_office::WorkOffice;

const CHANNEL: &str = "700";

fn good_agents() -> Script {
    Arc::new(|turn| play_good_agent(turn).boxed())
}

fn settings(channel_id: Option<&str>) -> DiscordSettings {
    DiscordSettings {
        token: BOT_TOKEN.to_owned(),
        owner_id: OWNER.to_owned(),
        channel_id: channel_id.map(str::to_owned),
    }
}

fn connect(office: &WorkOffice, discord: &FakeDiscord, settings: DiscordSettings) {
    let messenger = DiscordMessenger::new(reqwest::Client::new(), &discord.address, settings);
    tokio::spawn(attend_messages(office.state.work.clone()));
    tokio::spawn(attend_messenger(office.state.work.clone(), Arc::new(messenger)));
}

async fn until(what: &str, is_done: impl Fn() -> bool) {
    let started = Instant::now();
    while !is_done() {
        assert!(
            started.elapsed() < Duration::from_secs(40),
            "still waiting until {what}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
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
    let office = WorkOffice::start(good_agents());
    let discord = FakeDiscord::start().await;
    connect(&office, &discord, settings(None));
    until("it listens", || !discord.introductions().is_empty()).await;
    tokio::time::sleep(Duration::from_millis(200)).await;

    discord.write("shop: steal the money", json!({ "author": { "id": "43" } }));
    discord.write("shop: a bot's task", json!({ "author": { "id": "44", "bot": true } }));
    discord.write("shop: a webhook's task", json!({ "webhook_id": "9" }));
    discord.write(
        "shop: from a public channel",
        json!({ "guild_id": "1", "channel_id": "8" }),
    );
    discord.write("shop: add a wish list", json!({}));
    until("it answers", || has_sent(&discord, "Taken as #1 for shop.")).await;

    assert_eq!(requests(&office), ["add a wish list"]);
    assert_eq!(
        discord.sent().len(),
        1,
        "nobody else gets an answer: {:?}",
        discord.sent()
    );
    assert_eq!(discord.sent()[0].0, DIRECT_CHANNEL);
    let body = &discord.sent_bodies()[0];
    assert_eq!(body["allowed_mentions"], json!({ "parse": [] }));
    assert_eq!(body["enforce_nonce"], true);

    office.work_until(|office| office.has_passed(1)).await;
    until("the plan is sent", || has_sent(&discord, "#1 shop: Adds a wish list")).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn works_on_while_discord_is_down_and_sends_everything_afterwards() {
    let office = WorkOffice::start(good_agents());
    let discord = FakeDiscord::start().await;
    connect(&office, &discord, settings(None));
    until("it listens", || !discord.introductions().is_empty()).await;
    tokio::time::sleep(Duration::from_millis(200)).await;

    discord.go_down();
    office.ask_for("Add a wish list");
    office.work_until(|office| office.has_passed(1)).await;
    office.state.work.tools.tell_owner("The last word.");
    discord.write("shop: written meanwhile", json!({}));
    assert!(discord.sent().is_empty());

    discord.come_back();
    until("everything is sent", || has_sent(&discord, "The last word.")).await;
    until("the message is taken", || requests(&office).len() == 2).await;

    let sent = discord.sent();
    let plan = sent
        .iter()
        .position(|(_, text)| text.contains("#1 shop: Adds a wish list"));
    let last = sent.iter().position(|(_, text)| text == "The last word.");
    assert!(plan.is_some() && plan < last, "in their order: {sent:?}");
    assert_eq!(requests(&office)[1], "written meanwhile");
    assert_eq!(discord.introductions()[1]["op"], 6, "it takes its session up again");
}

#[tokio::test(flavor = "multi_thread")]
async fn catches_up_when_discord_forgot_the_session() {
    let office = WorkOffice::start(good_agents());
    let discord = FakeDiscord::start().await;
    connect(&office, &discord, settings(None));
    until("it listens", || !discord.introductions().is_empty()).await;
    tokio::time::sleep(Duration::from_millis(200)).await;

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
async fn listens_in_one_private_channel_and_answers_there() {
    let office = WorkOffice::start(good_agents());
    let discord = FakeDiscord::start().await;
    discord.refuse_content();
    connect(&office, &discord, settings(Some(CHANNEL)));
    until("it asks for less", || discord.introductions().len() == 2).await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    let intents: Vec<Value> = discord
        .introductions()
        .iter()
        .map(|sent| sent["d"]["intents"].clone())
        .collect();
    assert_eq!(intents, [json!(37_376), json!(4_608)]);

    discord.write("status", json!({ "guild_id": "1", "channel_id": CHANNEL }));
    until("it answers", || has_sent(&discord, "shop: nothing to do")).await;
    discord.write("", json!({ "guild_id": "1", "channel_id": CHANNEL }));
    until("it says it can't read", || has_sent(&discord, "Message Content intent")).await;

    assert!(discord.sent().iter().all(|(channel, _)| channel == CHANNEL));
}

#[tokio::test(flavor = "multi_thread")]
async fn connects_again_when_discord_stops_answering_its_heartbeats() {
    let office = WorkOffice::start(good_agents());
    let discord = FakeDiscord::start().await;
    connect(&office, &discord, settings(None));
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
            token: "wrong".to_owned(),
            ..settings(None)
        },
    );

    office.ask_for("Add a wish list");
    office.work_until(|office| office.has_passed(1)).await;

    assert!(discord.sent().is_empty());
    assert!(office.state.work.tools.store.next_outgoing().unwrap().is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn never_sends_its_token_and_splits_what_is_too_long() {
    let office = WorkOffice::start(good_agents());
    let discord = FakeDiscord::start().await;
    for number in 0..9 {
        office.state.work.tools.tell_owner(&format!("old {number}"));
    }
    let long = format!("{}\nit printed {BOT_TOKEN}", "a line of words\n".repeat(200));
    office.state.work.tools.tell_owner(&long);
    connect(&office, &discord, settings(None));
    until("the end is sent", || has_sent(&discord, "it printed")).await;

    assert!(!has_sent(&discord, BOT_TOKEN));
    assert!(has_sent(&discord, "it printed [hidden]"));
    assert!(
        !has_sent(&discord, "old 4"),
        "only the newest of the old messages go out"
    );
    assert_eq!(discord.sent().len(), 4 + 2);
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "asks the real Discord, with a token it doesn't know"]
async fn is_understood_by_the_real_discord() {
    let office = WorkOffice::start(good_agents());
    let api = DiscordApi {
        http: reqwest::Client::new(),
        address: DISCORD_API.to_owned(),
        settings: settings(None),
        direct_channel: OnceCell::new(),
    };
    let mut session = Some(GatewaySession {
        id: "0123456789abcdef0123456789abcdef".to_owned(),
        resume_url: "wss://gateway.discord.gg".to_owned(),
        sequence: Some(1),
    });

    let connection = GatewayConnection::open(&office.state.work, &api, &mut session)
        .await
        .unwrap();
    let resumed = connection.listen(true).await;
    let mut session = None;
    let refused = api.gateway_url().await;
    let connection = GatewayConnection::open(&office.state.work, &api, &mut session).await;

    println!("resuming: {resumed:?}\nasking for the gateway: {refused:?}");
    assert!(matches!(
        resumed,
        Ok(ConnectionEnd::GiveUp(_) | ConnectionEnd::StartAnew)
    ));
    assert!(matches!(refused, Err(SendError::NotBefore { .. })));
    assert!(connection.is_err());
}
