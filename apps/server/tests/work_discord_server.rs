mod support;

use std::sync::Arc;
use std::time::Duration;

use agent_office::work::chat::post_due_notes::post_due_notes;
use agent_office::work::discord::discord_client::DiscordClient;
use agent_office::work::discord::send_error::SendError;
use agent_office::work::discord::server::clean_refusal::CleanRefusal;
use agent_office::work::discord::server::clean_report::CleanReport;
use agent_office::work::discord::server::clean_request::CleanRequest;
use agent_office::work::discord::server::clean_server::clean_server;
use agent_office::work::discord::server::constants::{GENERAL_TOPIC, IDEAS_TOPIC, SERVER_PLACES};
use agent_office::work::discord::server::held_server::HeldServer;
use agent_office::work::discord::server::keep_clean_request::keep_clean_request;
use agent_office::work::discord::server::office_mark::OfficeMark;
use agent_office::work::discord::server::prepare_server::prepare_server;
use agent_office::work::discord::server::read_clean_request::read_clean_request;
use agent_office::work::discord::server::read_own_mark::read_own_mark;
use agent_office::work::discord::server::read_places::read_places;
use agent_office::work::discord::server::read_server_answer::read_server_answer;
use agent_office::work::discord::server::read_server_user::read_server_user;
use agent_office::work::discord::server::renamed_role::RenamedRole;
use agent_office::work::discord::server::server_answer::ServerAnswer;
use agent_office::work::discord::server::server_choice::ServerChoice;
use agent_office::work::discord::server::server_places::ServerPlaces;
use agent_office::work::discord::server::server_user::ServerUser;
use agent_office::work::discord::server::write_project_topic::write_project_topic;
use agent_office::work::owner::owner_note::OwnerNote;
use agent_office::work::owner::owner_place::OwnerPlace;
use futures_util::FutureExt;
use serde_json::{Value, json};

use support::connect_bot::connect_bot;
use support::constants::OFFICE_CONFIG_FILE;
use support::fake_discord::{BOT_TOKEN, FakeDiscord};
use support::fake_server::{PRIVATE_THREAD, SERVER, SERVER_NAME};
use support::play_good_agent::play_good_agent;
use support::scripted_turn::ScriptedTurn;
use support::until::until;
use support::work_office::{NOON, SHOP, WorkOffice};

/// What makes the test workspace's Nigar the shop's builder.
const NIGAR_BUILDS: &str = "  agents: {builder: ba-assistant}\n";
/// What makes her its reviewer instead.
const NIGAR_REVIEWS: &str = "  agents: {reviewer: ba-assistant}\n";
const OTHER_MARK: &str = "Used by the office “Blog office” (other-id).";
const THIRD_MARK: &str = "Used by the office “Photo office” (third-id).";
const INVITATION: &str = "https://discord.com/oauth2/authorize?client_id=101&scope=bot&permissions=";

fn office() -> WorkOffice {
    WorkOffice::start(Arc::new(|turn| play_good_agent(turn).boxed()))
}

fn blog_office() -> OfficeMark {
    OfficeMark {
        name: "Blog office".to_owned(),
        id: "other-id".to_owned(),
    }
}

/// A server whose only channel is another office's `general`, with its mark.
async fn server_of_another_office() -> FakeDiscord {
    let discord = FakeDiscord::start().await;
    let topic = format!("{GENERAL_TOPIC}\n{OTHER_MARK}");
    discord.server().channels = vec![json!({ "id": "1", "name": "general", "type": 0, "topic": topic })];

    discord
}

/// Keeps the bot off the server as if it had found the blog's office there.
fn hold_for_the_blog(office: &WorkOffice) {
    office.state.work.tools.server_hold.hold(HeldServer {
        server_id: SERVER.to_owned(),
        office: blog_office(),
        invitation: format!("{INVITATION}0"),
    });
}

async fn until_held(office: &WorkOffice) {
    until("the bot keeps off the server", || {
        office.state.work.tools.server_hold.held().is_some()
    })
    .await;
}

async fn until_asked(office: &WorkOffice) {
    until("the owner is asked about the server", || {
        let notes = office.state.work.tools.store.notes().unwrap();

        notes.iter().any(|note| note.text.contains("The Discord server"))
    })
    .await;
}

fn saved_answer(office: &WorkOffice) -> Option<ServerAnswer> {
    read_server_answer(&office.state.work.tools.store, SERVER).unwrap()
}

fn saved_choice(office: &WorkOffice) -> Option<ServerChoice> {
    saved_answer(office).map(|answer| answer.choice)
}

/// Whether the bot only read the server, and never connected.
fn only_looked(discord: &FakeDiscord) -> bool {
    let requests = discord.requests();

    requests.iter().all(|request| request.starts_with("GET ")) && discord.introductions().is_empty()
}

fn channel_by_id(discord: &FakeDiscord, id: &str) -> Value {
    let server = discord.server();

    server
        .channels
        .iter()
        .find(|channel| channel["id"] == id)
        .unwrap()
        .clone()
}

/// Every request about a channel, or about what is in it.
fn requests_on(discord: &FakeDiscord, id: &str) -> Vec<String> {
    let channel = format!("/channels/{id}");
    let inside = format!("{channel}/");

    discord
        .requests()
        .into_iter()
        .filter(|request| {
            let path = request.split(' ').nth(1).unwrap_or_default();

            path == channel || path.starts_with(&inside)
        })
        .collect()
}

fn client(discord: &FakeDiscord) -> DiscordClient {
    DiscordClient::new(reqwest::Client::new(), &discord.address, BOT_TOKEN)
}

async fn prepare(office: &WorkOffice, discord: &FakeDiscord) -> Option<ServerPlaces> {
    prepare_server(&office.state.work.tools, &client(discord), SERVER)
        .await
        .ok()
}

/// One more try of a clean, which adds to what the tries before it changed.
async fn clean_again(office: &WorkOffice, discord: &FakeDiscord, report: &mut CleanReport) -> Result<(), SendError> {
    clean_server(&office.state.work.tools, &client(discord), SERVER, report).await
}

/// A clean in one try.
async fn clean(office: &WorkOffice, discord: &FakeDiscord) -> Result<CleanReport, SendError> {
    let mut report = CleanReport::default();

    clean_again(office, discord, &mut report).await.map(|()| report)
}

/// Changes what the office knows of the server, as an earlier start could have left it.
fn change_places(office: &WorkOffice, change: impl FnOnce(&mut ServerPlaces)) {
    let store = &office.state.work.tools.store;
    let mut places = read_places(store, SERVER).unwrap();
    change(&mut places);
    store.set_value(SERVER_PLACES, &places).unwrap();
}

/// What was asked of the server since `asked` requests, apart from reading it.
fn changes_since(discord: &FakeDiscord, asked: usize) -> Vec<String> {
    let requests = discord.requests();

    requests[asked..]
        .iter()
        .filter(|request| !request.starts_with("GET "))
        .cloned()
        .collect()
}

/// What was asked of a channel since `asked` requests, apart from reading it.
fn changes_on(discord: &FakeDiscord, asked: usize, id: &str) -> Vec<String> {
    let channel = format!("/channels/{id}");

    changes_since(discord, asked)
        .into_iter()
        .filter(|request| request.split(' ').nth(1) == Some(channel.as_str()))
        .collect()
}

fn refusal(name: &str) -> CleanRefusal {
    CleanRefusal {
        name: name.to_owned(),
        reason: "Discord answered 403 Forbidden: Missing Permissions".to_owned(),
    }
}

/// A role shaped like one the office makes for a colleague.
fn stray_role(id: &str, name: &str) -> Value {
    json!({
        "id": id,
        "name": name,
        "permissions": "0",
        "mentionable": true,
        "managed": false,
        "color": 0,
        "hoist": false
    })
}

fn texts(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn renamed(old_name: &str, new_name: &str) -> RenamedRole {
    RenamedRole {
        old_name: old_name.to_owned(),
        new_name: new_name.to_owned(),
    }
}

/// A server the office prepared, with what Discord, the owner and another office left in it besides, by
/// id: Discord's “Text Channels” (10) around the office's `general`, its “Voice Channels” (11) with a
/// voice channel (12), an empty `chat` (13), the old `tasks` (14) with a message, a `plans` forum (15)
/// with a post, a put-away project's channel (16) in the archive (17), another office's channel (18)
/// moved into its category (19), and the community's rules (20) and updates (21) channels.
async fn cluttered_server(office: &WorkOffice) -> FakeDiscord {
    let discord = FakeDiscord::start().await;
    prepare(office, &discord).await.unwrap();
    {
        let mut server = discord.server();
        server.channels[0]["parent_id"] = json!("10");
        server.channels.extend([
            json!({ "id": "10", "name": "Text Channels", "type": 4 }),
            json!({ "id": "11", "name": "Voice Channels", "type": 4 }),
            json!({ "id": "12", "name": "General", "type": 2, "parent_id": "11" }),
            json!({ "id": "13", "name": "chat", "type": 0, "parent_id": "10" }),
            json!({ "id": "14", "name": "tasks", "type": 0 }),
            json!({ "id": "15", "name": "plans", "type": 15 }),
            json!({ "id": "16", "name": "blog", "type": 0, "parent_id": "17" }),
            json!({ "id": "17", "name": "archive", "type": 4 }),
            json!({ "id": "18", "name": "news", "type": 0, "parent_id": "19" }),
            json!({ "id": "19", "name": "Blog office", "type": 4 }),
            json!({ "id": "20", "name": "rules", "type": 0 }),
            json!({ "id": "21", "name": "moderators", "type": 0 }),
        ]);
        let post = json!({ "id": "30", "name": "A plan", "type": 11, "parent_id": "15" });
        server.threads.push(post);
        server.rules_channel = Some("20".to_owned());
        server.updates_channel = Some("21".to_owned());
    }
    discord.write_in("tasks", "An old task.", json!({}));
    change_places(office, |places| {
        places.project_channels.insert("blog".to_owned(), "16".to_owned());
        places.put_away.push("blog".to_owned());
        places.archive = Some("17".to_owned());
        places.moved_channels.push("18".to_owned());
    });

    discord
}

/// Each channel's name with the category it is in.
fn layout(discord: &FakeDiscord) -> Vec<(String, Value)> {
    let server = discord.server();

    server
        .channels
        .iter()
        .map(|channel| {
            (
                channel["name"].as_str().unwrap().to_owned(),
                channel["parent_id"].clone(),
            )
        })
        .collect()
}

/// What a clean leaves of the cluttered server.
fn assert_cleaned(discord: &FakeDiscord) {
    let in_category = |name: &str, category: Value| (name.to_owned(), category);
    assert_eq!(
        layout(discord),
        [
            in_category("general", json!("10")),
            in_category("shop", Value::Null),
            in_category("ideas", Value::Null),
            in_category("Text Channels", Value::Null),
            in_category("tasks", json!("17")),
            in_category("plans", json!("17")),
            in_category("blog", json!("17")),
            in_category("archive", Value::Null),
            in_category("news", json!("19")),
            in_category("Blog office", Value::Null),
            in_category("rules", Value::Null),
            in_category("moderators", Value::Null),
        ]
    );
}

async fn read_user(office: &WorkOffice, discord: &FakeDiscord) -> ServerUser {
    read_server_user(&office.state.work.tools, &client(discord), SERVER)
        .await
        .unwrap()
}

fn names(things: &[Value]) -> Vec<&str> {
    things.iter().map(|thing| thing["name"].as_str().unwrap()).collect()
}

fn topic_of_general(discord: &FakeDiscord) -> String {
    discord.server().channel("general")["topic"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn other_office(name: &str, id: &str) -> ServerUser {
    ServerUser::Other {
        server_name: SERVER_NAME.to_owned(),
        office: OfficeMark {
            name: name.to_owned(),
            id: id.to_owned(),
        },
    }
}

/// What the office's chat asked about the server.
fn questions_in_chat(office: &WorkOffice) -> Vec<String> {
    let chat = office.chat().into_iter().map(|(_, text)| text);

    chat.filter(|text| text.contains("The Discord server")).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn makes_only_what_is_missing_in_the_server() {
    let office = office();
    let discord = FakeDiscord::start().await;
    discord.server().channels = vec![
        json!({ "id": "1", "name": "general", "type": 0 }),
        json!({ "id": "2", "name": "shop", "type": 0 }),
        json!({ "id": "3", "name": "ideas", "type": 0 }),
    ];
    discord.server().roles = vec![json!({ "id": "4", "name": "Builder", "managed": true })];

    let places = prepare(&office, &discord).await.unwrap();

    let server = discord.server();
    assert_eq!(names(&server.channels), ["general", "shop", "ideas", "ideas"]);
    let forum = &server.channels[3];
    assert_eq!(forum["type"], 15);
    assert_eq!(
        names(forum["available_tags"].as_array().unwrap()),
        ["Approved", "Rejected", "shop"]
    );
    assert_eq!(
        names(&server.roles),
        ["Builder", "Coordinator", "Builder", "Reviewer", "QA"]
    );
    assert!(server.roles[1..].iter().all(|role| role["permissions"] == "0"));
    assert_eq!(places.general_channel.as_deref(), Some("1"));
    assert_eq!(places.project_channels["shop"], "2");
    assert_eq!(places.ideas_channel.as_deref(), forum["id"].as_str());
    assert_eq!(places.roles.len(), 4);
}

#[tokio::test(flavor = "multi_thread")]
async fn makes_nothing_twice_even_when_the_owner_renamed_it() {
    let mut office = office();
    let discord = FakeDiscord::start().await;
    discord.server().refuses_roles = true;
    assert!(prepare(&office, &discord).await.is_none());

    discord.server().refuses_roles = false;
    let first = prepare(&office, &discord).await.unwrap();
    let changes = {
        let mut server = discord.server();
        server.channels[0]["name"] = json!("work");
        server.channels[1]["name"] = json!("customers");
        server.channels[2]["name"] = json!("wishes");
        server.roles[0]["name"] = json!("The planner");
        server.changes
    };
    office.restart().await;
    let second = prepare(&office, &discord).await.unwrap();

    assert_eq!(first, second);
    assert_eq!(discord.server().changes, changes);
    assert_eq!(discord.server().channels.len(), 3);
}

#[tokio::test(flavor = "multi_thread")]
async fn puts_a_projects_channel_away_with_the_project_and_brings_it_back() {
    let mut office = WorkOffice::start_home(Arc::new(|turn| play_good_agent(turn).boxed()));
    let discord = FakeDiscord::start().await;
    let first = prepare(&office, &discord).await.unwrap();
    assert_eq!(names(&discord.server().channels), ["general", "shop", "blog", "ideas"]);
    assert!(first.open_channels().contains(&discord.channel_id("blog").as_str()));
    let home = office.root().canonicalize().unwrap().join("home");
    let blog = home.join("repos/blog").join(OFFICE_CONFIG_FILE);
    let blog_office = std::fs::read_to_string(&blog).unwrap();
    let home_office = std::fs::read_to_string(home.join("office.yml")).unwrap();

    std::fs::write(&blog, "work: [").unwrap();
    office.restart().await;
    prepare(&office, &discord).await.unwrap();
    assert_eq!(discord.server().channels.len(), 4, "a broken repository isn't gone");

    std::fs::write(&blog, blog_office).unwrap();
    let without_blog = home_office.replace("  blog: {github: example-org/blog}\n", "");
    std::fs::write(home.join("office.yml"), without_blog).unwrap();
    office.restart().await;
    let second = prepare(&office, &discord).await.unwrap();
    let archive = discord.channel_id("archive");
    assert_eq!(discord.server().channel("archive")["type"], 4);
    assert_eq!(discord.server().channel("blog")["parent_id"], json!(archive));
    assert_eq!(second.place_of(&discord.channel_id("blog")), None);
    let changes = discord.server().changes;
    prepare(&office, &discord).await.unwrap();
    assert_eq!(discord.server().changes, changes, "it is put away once");

    std::fs::write(home.join("office.yml"), home_office).unwrap();
    office.restart().await;
    let third = prepare(&office, &discord).await.unwrap();
    assert_eq!(discord.server().channel("blog")["parent_id"], Value::Null);
    assert_eq!(third.project_channels, first.project_channels);
    assert_eq!(third.open_channels(), first.open_channels());
}

#[tokio::test(flavor = "multi_thread")]
async fn keeps_its_id_across_restarts_and_is_named_after_its_only_project() {
    let mut office = office();
    let first = read_own_mark(&office.state.work.tools).unwrap();

    office.restart().await;
    let second = read_own_mark(&office.state.work.tools).unwrap();

    assert_eq!(first, second);
    assert_eq!(first.name, "shop");
    assert_eq!(first.id.len(), 8);
}

#[tokio::test(flavor = "multi_thread")]
async fn marks_a_server_it_used_before_and_keeps_the_owners_topic() {
    let office = office();
    let discord = FakeDiscord::start().await;
    assert_eq!(
        read_user(&office, &discord).await,
        ServerUser::Free,
        "nothing is there yet"
    );
    prepare(&office, &discord).await.unwrap();
    let mark = read_own_mark(&office.state.work.tools).unwrap();
    let line = format!("Used by the office “shop” ({}).", mark.id);
    assert_eq!(topic_of_general(&discord), format!("{GENERAL_TOPIC}\n{line}"));

    discord.server().channels[0]["topic"] = json!("Our corner, as before marks.");
    assert_eq!(read_user(&office, &discord).await, ServerUser::Free);
    let asked = discord.requests().len();
    prepare(&office, &discord).await.unwrap();

    assert_eq!(
        topic_of_general(&discord),
        format!("Our corner, as before marks.\n{line}")
    );
    let general = format!("PATCH /channels/{}", discord.channel_id("general"));
    let changes: Vec<String> = discord.requests()[asked..]
        .iter()
        .filter(|request| !request.starts_with("GET "))
        .cloned()
        .collect();
    assert_eq!(changes, [general], "one change marks it");
    assert_eq!(read_user(&office, &discord).await, ServerUser::Ours);
}

#[tokio::test(flavor = "multi_thread")]
async fn takes_office_channels_it_never_made_for_an_earlier_offices() {
    let office = office();
    let discord = FakeDiscord::start().await;
    discord.server().channels = vec![
        json!({ "id": "1", "name": "general", "type": 0, "topic": "The owner's own words." }),
        json!({ "id": "2", "name": "ideas", "type": 15, "topic": IDEAS_TOPIC }),
    ];

    assert_eq!(read_user(&office, &discord).await, other_office("earlier office", ""));

    discord.server().channels[1]["topic"] = json!("Ideas, by the owner.");
    assert_eq!(read_user(&office, &discord).await, ServerUser::Free);
    assert!(discord.requests().iter().all(|request| request.starts_with("GET ")));
}

#[tokio::test(flavor = "multi_thread")]
async fn sees_another_offices_mark_beside_its_own() {
    let office = office();
    let discord = FakeDiscord::start().await;
    prepare(&office, &discord).await.unwrap();
    assert_eq!(read_user(&office, &discord).await, ServerUser::Ours);

    discord.server().channels[1]["topic"] = json!(format!("The shop.\n{OTHER_MARK}"));

    assert_eq!(
        read_user(&office, &discord).await,
        other_office("Blog office", "other-id")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn stays_off_a_server_another_office_marked_and_asks_once() {
    let mut office = office();
    let discord = server_of_another_office().await;
    let topic = format!("{GENERAL_TOPIC}\n{OTHER_MARK}");

    let bot = connect_bot(&office, &discord);
    until_asked(&office).await;
    bot.abort();
    post_due_notes(&office.state.work.tools).unwrap();

    let questions = questions_in_chat(&office);
    assert_eq!(questions.len(), 1, "{:?}", office.chat());
    for words in [
        "“Example server”",
        "“Blog office”",
        "“continue here”",
        "“new server”",
        "“not this server”",
    ] {
        assert!(questions[0].contains(words), "{words} in {}", questions[0]);
    }
    office.state.work.tools.tell_owner(OwnerNote::reply("Here alone."));
    post_due_notes(&office.state.work.tools).unwrap();
    assert_eq!(office.chat().last().unwrap().1, "Here alone.");
    assert!(
        office.state.work.tools.store.notes().unwrap().is_empty(),
        "nothing waits for Discord"
    );

    office.restart().await;
    let bot = connect_bot(&office, &discord);
    until_held(&office).await;
    bot.abort();
    assert!(
        office.state.work.tools.store.notes().unwrap().is_empty(),
        "it isn't asked again"
    );

    assert!(only_looked(&discord), "{:?}", discord.requests());
    assert_eq!(discord.server().channels.len(), 1);
    assert_eq!(topic_of_general(&discord), topic);
}

#[tokio::test(flavor = "multi_thread")]
async fn understands_the_answers_only_while_a_server_is_held_back() {
    let office = WorkOffice::start(Arc::new(|turn: ScriptedTurn| {
        async move { turn.is_for_the_coordinator().then(|| json!("Here with what?")) }.boxed()
    }));

    let said = office.say("Continue here.").await;
    assert!(said.contains("Here with what?"), "the coordinator answers it: {said}");
    assert_eq!(saved_answer(&office), None);
    assert_eq!(office.say("continue").await, "We're back on it.");

    hold_for_the_blog(&office);
    for (text, choice) in [
        ("CONTINUE HERE!", ServerChoice::ContinueHere),
        ("New server?", ServerChoice::NewServer),
        ("use this server.", ServerChoice::ContinueHere),
        ("Не этот сервер", ServerChoice::NotThisServer),
        ("Продолжить здесь", ServerChoice::ContinueHere),
        ("новый сервер!", ServerChoice::NewServer),
        ("Burada davam et.", ServerChoice::ContinueHere),
        ("YENI SERVER", ServerChoice::NewServer),
        ("bu server yox!", ServerChoice::NotThisServer),
    ] {
        office.say(text).await;
        let answer = saved_answer(&office);
        assert_eq!(answer.as_ref().map(|answer| answer.choice), Some(choice), "{text}");
        assert_eq!(answer.unwrap().office, blog_office(), "{text}");
    }
    assert_eq!(office.say("continue").await, "We're back on it.", "still resume");
}

#[tokio::test(flavor = "multi_thread")]
async fn gives_a_new_servers_steps_and_stays_off_for_good_after_not_this_server() {
    let mut office = office();
    let discord = server_of_another_office().await;
    let bot = connect_bot(&office, &discord);
    until_asked(&office).await;
    office.told();

    let said = office.say("New server!").await;
    for words in [
        INVITATION,
        "new server",
        "`agent-office setup`",
        "new server's id",
        "Start the office again",
    ] {
        assert!(said.contains(words), "{words} in {said}");
    }
    bot.abort();
    office.restart().await;
    assert_eq!(saved_choice(&office), Some(ServerChoice::NewServer), "it is kept");

    let bot = connect_bot(&office, &discord);
    until_held(&office).await;
    assert!(office.told().is_empty(), "it isn't asked again");
    let said = office.say("Bu server yox.").await;
    assert!(said.contains("won't ask about it again"), "{said}");
    assert!(said.contains("run `agent-office setup` with another server"), "{said}");
    assert_eq!(
        saved_choice(&office),
        Some(ServerChoice::NotThisServer),
        "it takes the place of the first"
    );
    bot.abort();

    let third = format!("{GENERAL_TOPIC}\n{THIRD_MARK}");
    discord.server().channels[0]["topic"] = json!(third);
    office.restart().await;
    let bot = connect_bot(&office, &discord);
    until_held(&office).await;
    bot.abort();
    assert!(office.told().is_empty(), "it isn't asked about any office");
    assert_eq!(saved_choice(&office), Some(ServerChoice::NotThisServer));

    assert!(only_looked(&discord), "{:?}", discord.requests());
    assert_eq!(discord.server().changes, 0);
    assert_eq!(discord.server().channels.len(), 1);
    assert_eq!(topic_of_general(&discord), third);
}

#[tokio::test(flavor = "multi_thread")]
async fn takes_the_server_over_and_moves_the_other_offices_channels_out_of_the_way() {
    let office = office();
    let discord = FakeDiscord::start().await;
    let marked = format!("Their corner.\n{GENERAL_TOPIC}\n{OTHER_MARK}");
    discord.server().channels = vec![
        json!({ "id": "1", "name": "general", "type": 0, "topic": marked }),
        json!({ "id": "2", "name": "shop", "type": 0, "topic": write_project_topic("shop") }),
        json!({ "id": "3", "name": "ideas", "type": 15, "topic": IDEAS_TOPIC }),
        json!({ "id": "4", "name": "random", "type": 0, "topic": "The owner's own." }),
    ];
    discord.write_in("general", "An old word.", json!({}));
    let bot = connect_bot(&office, &discord);
    until_asked(&office).await;
    office.told();

    let said = office.say("Continue here.").await;
    assert!(said.contains("into the category “Blog office”"), "{said}");
    until("it connects", || !discord.introductions().is_empty()).await;
    until("its own server is ready", || {
        let places = read_places(&office.state.work.tools.store, SERVER).unwrap();

        places.ideas_channel.is_some() && places.roles.len() == 4
    })
    .await;
    bot.abort();

    let told = format!("{said}\n{}", office.told().join("\n"));
    assert!(
        told.contains("The channels of the office “Blog office” are in the category “Blog office” now"),
        "{told}"
    );
    let category = discord.channel_id("Blog office");
    assert_eq!(discord.server().channel("Blog office")["type"], 4);
    for id in ["1", "2", "3"] {
        assert_eq!(channel_by_id(&discord, id)["parent_id"], json!(category), "{id}");
        assert_eq!(
            requests_on(&discord, id),
            [format!("PATCH /channels/{id}")],
            "{id} only moves"
        );
    }
    assert_eq!(
        channel_by_id(&discord, "1")["topic"],
        format!("Their corner.\n{GENERAL_TOPIC}")
    );
    assert_eq!(channel_by_id(&discord, "4")["parent_id"], Value::Null);
    assert_eq!(
        discord.words_in("1"),
        [("the owner".to_owned(), "An old word.".to_owned())]
    );
    assert!(discord.requests().iter().all(|request| !request.starts_with("DELETE ")));

    let places = read_places(&office.state.work.tools.store, SERVER).unwrap();
    assert_eq!(places.moved_channels, ["2", "3", "1"]);
    let general = places.general_channel.clone().unwrap();
    let own = [
        general.clone(),
        places.project_channels["shop"].clone(),
        places.ideas_channel.clone().unwrap(),
    ];
    assert!(
        own.iter().all(|id| !["1", "2", "3", "4"].contains(&id.as_str())),
        "{own:?}"
    );
    let mark = read_own_mark(&office.state.work.tools).unwrap();
    assert_eq!(
        channel_by_id(&discord, &general)["topic"],
        format!("{GENERAL_TOPIC}\nUsed by the office “shop” ({}).", mark.id)
    );
    assert_eq!(read_user(&office, &discord).await, ServerUser::Ours);
}

#[tokio::test(flavor = "multi_thread")]
async fn asks_again_when_a_third_office_marks_the_server() {
    let office = office();
    let discord = FakeDiscord::start().await;
    let topic = format!("{GENERAL_TOPIC}\n{THIRD_MARK}");
    discord.server().channels = vec![json!({ "id": "1", "name": "general", "type": 0, "topic": topic })];
    hold_for_the_blog(&office);
    office.say("continue here").await;
    office.state.work.tools.server_hold.release();

    let bot = connect_bot(&office, &discord);
    until_asked(&office).await;
    until_held(&office).await;
    bot.abort();

    let asked = office.told().join("\n");
    assert!(asked.contains("is used by the office “Photo office”"), "{asked}");
    assert_eq!(
        saved_answer(&office).unwrap().office,
        blog_office(),
        "the answer stays as it was"
    );
    assert!(only_looked(&discord), "{:?}", discord.requests());
    assert_eq!(discord.server().changes, 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn tells_what_discord_refused_once_and_tries_again_by_itself() {
    let office = office();
    let discord = server_of_another_office().await;
    discord.server().refuses_moves = true;
    let bot = connect_bot(&office, &discord);
    until_asked(&office).await;
    office.told();

    office.say("продолжай здесь").await;
    until("it tells what Discord refused", || {
        let notes = office.state.work.tools.store.notes().unwrap();

        notes.iter().any(|note| note.text.contains("Missing Permissions"))
    })
    .await;
    let refused = office.told().join("\n");
    assert!(
        refused.contains("I couldn't move the channels of the office “Blog office” yet: Discord answered 403 Forbidden: Missing Permissions. I'll keep trying by myself."),
        "{refused}"
    );
    assert!(discord.introductions().is_empty(), "it stays off meanwhile");

    discord.server().refuses_moves = false;
    until("it moves the channel by itself", || {
        channel_by_id(&discord, "1")["parent_id"].is_string()
    })
    .await;
    until("it connects", || !discord.introductions().is_empty()).await;
    bot.abort();

    let later = office.told().join("\n");
    assert!(later.contains("are in the category “Blog office” now"), "{later}");
    assert!(!later.contains("Missing Permissions"), "it is told once: {later}");
    let categories = discord
        .server()
        .channels
        .iter()
        .filter(|channel| channel["type"] == 4)
        .count();
    assert_eq!(categories, 1, "the category is made once");
    assert_eq!(channel_by_id(&discord, "1")["topic"], GENERAL_TOPIC);
}

#[tokio::test(flavor = "multi_thread")]
async fn waits_for_discord_before_it_starts_anything() {
    let office = office();
    let discord = FakeDiscord::start().await;
    discord.go_down();

    let bot = connect_bot(&office, &discord);
    until("it tries to read the server", || !discord.requests().is_empty()).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(discord.requests(), [format!("GET /guilds/{SERVER}")]);
    assert!(discord.introductions().is_empty());

    discord.come_back();
    until("it connects", || !discord.introductions().is_empty()).await;
    until("it marks the server", || {
        let server = discord.server();
        let mut topics = server.channels.iter().filter_map(|channel| channel["topic"].as_str());

        topics.any(|topic| topic.contains("Used by the office “shop”"))
    })
    .await;
    bot.abort();
}

#[tokio::test(flavor = "multi_thread")]
async fn deletes_empty_leftovers_and_moves_the_rest_into_the_archive() {
    let office = office();
    let discord = cluttered_server(&office).await;
    let asked = discord.requests().len();

    let report = clean(&office, &discord).await.unwrap();

    assert_eq!(
        report,
        CleanReport {
            deleted_channels: texts(&["General", "chat"]),
            deleted_categories: texts(&["Voice Channels"]),
            moved_channels: texts(&["tasks", "plans"]),
            ..CleanReport::default()
        }
    );
    assert_cleaned(&discord);
    assert_eq!(
        requests_on(&discord, "12"),
        ["GET /channels/12/messages", "DELETE /channels/12"]
    );
    assert_eq!(
        requests_on(&discord, "13"),
        [
            "GET /channels/13/messages",
            "GET /channels/13/threads/archived/public",
            "GET /channels/13/threads/archived/private",
            "DELETE /channels/13"
        ]
    );
    assert_eq!(
        changes_on(&discord, asked, "14"),
        ["PATCH /channels/14"],
        "tasks only moves"
    );
    assert_eq!(
        channel_by_id(&discord, "14"),
        json!({ "id": "14", "name": "tasks", "type": 0, "parent_id": "17" }),
        "the move sends nothing but the category"
    );
    assert_eq!(
        discord.words_in("14"),
        [("the owner".to_owned(), "An old task.".to_owned())]
    );
    let places = read_places(&office.state.work.tools.store, SERVER).unwrap();
    let own = [
        places.general_channel.clone().unwrap(),
        places.project_channels["shop"].clone(),
        places.ideas_channel.clone().unwrap(),
    ];
    let others = ["10", "16", "17", "18", "19", "20", "21", "30"].map(str::to_owned);
    for id in own.iter().chain(&others) {
        assert!(changes_on(&discord, asked, id).is_empty(), "{id} stays as it is");
    }
    assert_eq!(places.archive.as_deref(), Some("17"));
}

#[tokio::test(flavor = "multi_thread")]
async fn moves_a_channel_whose_threads_were_put_away_or_cant_be_read() {
    let office = office();
    let discord = FakeDiscord::start().await;
    prepare(&office, &discord).await.unwrap();
    {
        let mut server = discord.server();
        server.channels.extend([
            json!({ "id": "13", "name": "plans", "type": 15 }),
            json!({ "id": "14", "name": "chat", "type": 0 }),
            json!({ "id": "15", "name": "staff", "type": 0 }),
        ]);
        server.threads.extend([
            json!({ "id": "30", "name": "A plan", "type": 11, "parent_id": "13" }),
            json!({ "id": "31", "name": "A talk", "type": 11, "parent_id": "14" }),
            json!({ "id": "32", "name": "Pay", "type": PRIVATE_THREAD, "parent_id": "15" }),
        ]);
        for thread in ["30", "31", "32"] {
            server.archive_thread(thread, "2026-12-01T00:00:00.000000+00:00");
        }
    }
    let asked = discord.requests().len();

    let report = clean(&office, &discord).await.unwrap();

    assert_eq!(
        report,
        CleanReport {
            moved_channels: texts(&["plans", "chat", "staff"]),
            made_archive: true,
            ..CleanReport::default()
        }
    );
    let changes = changes_since(&discord, asked);
    assert!(
        changes.iter().all(|change| !change.starts_with("DELETE ")),
        "{changes:?}"
    );
    let read = |id: &str, list: &str| requests_on(&discord, id).contains(&format!("GET /channels/{id}/{list}"));
    assert!(read("13", "threads/archived/public"), "the forum's posts put away");
    assert!(!read("13", "messages"), "a forum holds no messages");
    assert!(read("15", "threads/archived/private"));
    for thread in ["30", "31", "32"] {
        assert!(discord.server().has_place(thread), "{thread} stays");
    }

    discord
        .server()
        .channels
        .push(json!({ "id": "16", "name": "notes", "type": 0 }));
    discord.server().hides_private_threads = true;
    let report = clean(&office, &discord).await.unwrap();

    assert_eq!(
        report,
        CleanReport {
            moved_channels: texts(&["notes"]),
            ..CleanReport::default()
        },
        "its private threads couldn't be read"
    );
    assert!(discord.server().has_place("16"));
}

#[tokio::test(flavor = "multi_thread")]
async fn changes_nothing_when_it_cleans_again() {
    let office = office();
    let discord = cluttered_server(&office).await;
    clean(&office, &discord).await.unwrap();
    let asked = discord.requests().len();

    let report = clean(&office, &discord).await.unwrap();

    assert_eq!(report, CleanReport::default());
    assert_cleaned(&discord);
    let changes = changes_since(&discord, asked);
    assert!(changes.is_empty(), "{changes:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn ends_the_same_after_discord_is_gone_or_slows_it_down() {
    let office = office();
    let discord = cluttered_server(&office).await;
    let mut report = CleanReport::default();
    discord.go_down();
    let gone = clean_again(&office, &discord, &mut report).await;
    assert!(matches!(gone, Err(SendError::Unreachable(_))), "{gone:?}");
    assert_eq!(report, CleanReport::default());

    discord.come_back();
    discord.server().slows_moves = true;
    let slowed = clean_again(&office, &discord, &mut report).await;
    assert!(matches!(slowed, Err(SendError::NotBefore { .. })), "{slowed:?}");
    assert!(!discord.server().has_place("12"), "it got as far as the moves");
    let begun = CleanReport {
        deleted_channels: texts(&["General", "chat"]),
        ..CleanReport::default()
    };
    assert_eq!(report, begun, "what the try changed before it was slowed down");

    discord.server().slows_moves = false;
    clean_again(&office, &discord, &mut report).await.unwrap();

    assert_eq!(
        report,
        CleanReport {
            deleted_categories: texts(&["Voice Channels"]),
            moved_channels: texts(&["tasks", "plans"]),
            ..begun
        },
        "the last try adds what it changed, and names nothing twice"
    );
    assert_cleaned(&discord);
}

#[tokio::test(flavor = "multi_thread")]
async fn names_only_what_discord_refused_in_the_last_try() {
    let office = office();
    let discord = cluttered_server(&office).await;
    let mut report = CleanReport::default();
    {
        let mut server = discord.server();
        server.locked.push("13".to_owned());
        server.slows_moves = true;
    }
    let slowed = clean_again(&office, &discord, &mut report).await;
    assert!(matches!(slowed, Err(SendError::NotBefore { .. })), "{slowed:?}");
    assert_eq!(report.refused, [refusal("chat")]);

    discord.server().slows_moves = false;
    clean_again(&office, &discord, &mut report).await.unwrap();
    assert_eq!(report.refused, [refusal("chat")], "it is refused again, and named once");

    discord.server().locked.clear();
    clean_again(&office, &discord, &mut report).await.unwrap();

    assert_eq!(
        report,
        CleanReport {
            deleted_channels: texts(&["General", "chat"]),
            deleted_categories: texts(&["Voice Channels"]),
            moved_channels: texts(&["tasks", "plans"]),
            ..CleanReport::default()
        },
        "nothing is refused any more"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn keeps_each_change_with_the_owners_wish_before_the_try_ends() {
    let office = office();
    let discord = cluttered_server(&office).await;
    let store = &office.state.work.tools.store;
    let wish = CleanRequest {
        asked_at: NOON,
        place: OwnerPlace::General,
        server_id: SERVER.to_owned(),
        changed: CleanReport::default(),
    };
    keep_clean_request(store, wish.clone()).unwrap();
    discord.server().slows_moves = true;
    let mut report = CleanReport::default();

    let slowed = clean_again(&office, &discord, &mut report).await;

    assert!(matches!(slowed, Err(SendError::NotBefore { .. })), "{slowed:?}");
    let begun = CleanRequest {
        changed: CleanReport {
            deleted_channels: texts(&["General", "chat"]),
            ..CleanReport::default()
        },
        ..wish.clone()
    };
    assert_eq!(read_clean_request(store).unwrap(), Some(begun));

    let elsewhere = CleanRequest {
        server_id: "another-server".to_owned(),
        ..wish
    };
    keep_clean_request(store, elsewhere.clone()).unwrap();
    discord.server().slows_moves = false;
    clean_again(&office, &discord, &mut report).await.unwrap();

    assert_eq!(report.moved_channels, ["tasks", "plans"]);
    assert_eq!(
        read_clean_request(store).unwrap(),
        Some(elsewhere),
        "a wish for another server stays as it is"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn doesnt_tell_of_an_archive_that_an_earlier_try_made() {
    let office = office();
    let discord = FakeDiscord::start().await;
    prepare(&office, &discord).await.unwrap();
    let tasks = json!({ "id": "19", "name": "tasks", "type": 0 });
    discord.server().channels.push(tasks);
    discord.write_in("tasks", "An old task.", json!({}));
    discord.server().slows_moves = true;
    let mut report = CleanReport::default();
    let slowed = clean_again(&office, &discord, &mut report).await;
    assert!(matches!(slowed, Err(SendError::NotBefore { .. })), "{slowed:?}");
    assert_eq!(
        discord.server().channel("archive")["type"],
        4,
        "the first try made the archive"
    );

    {
        let mut server = discord.server();
        server.slows_moves = false;
        server.refuses_moves = true;
    }
    clean_again(&office, &discord, &mut report).await.unwrap();

    assert_eq!(
        report,
        CleanReport {
            made_archive: true,
            refused: vec![refusal("tasks")],
            ..CleanReport::default()
        },
        "the archive that went again is no change"
    );
    assert!(discord.server().channels.iter().all(|channel| channel["type"] != 4));
}

#[tokio::test(flavor = "multi_thread")]
async fn tells_what_discord_refused_and_goes_on_with_the_rest() {
    let office = office();
    let discord = cluttered_server(&office).await;
    discord.server().refuses_moves = true;

    let report = clean(&office, &discord).await.unwrap();

    assert_eq!(report.refused, [refusal("tasks"), refusal("plans")]);
    assert_eq!(report.deleted_channels, ["General", "chat"]);
    assert_eq!(report.deleted_categories, ["Voice Channels"]);
    assert_eq!(channel_by_id(&discord, "14")["parent_id"], Value::Null);

    {
        let mut server = discord.server();
        server.refuses_moves = false;
        server.refuses_deletes = true;
        let stage = json!({ "id": "22", "name": "stage", "type": 13, "parent_id": "10" });
        server.channels.push(stage);
    }
    let report = clean(&office, &discord).await.unwrap();

    assert_eq!(report.refused, [refusal("stage")]);
    assert_eq!(report.moved_channels, ["tasks", "plans"]);
    assert!(discord.server().has_place("22"));
}

#[tokio::test(flavor = "multi_thread")]
async fn deletes_an_archive_left_without_channels_and_forgets_it() {
    let office = office();
    let discord = FakeDiscord::start().await;
    prepare(&office, &discord).await.unwrap();
    discord.server().channels.extend([
        json!({ "id": "17", "name": "archive", "type": 4 }),
        json!({ "id": "18", "name": "old-shop", "type": 0, "parent_id": "17" }),
    ]);
    change_places(&office, |places| places.archive = Some("17".to_owned()));

    let report = clean(&office, &discord).await.unwrap();

    assert_eq!(report.deleted_channels, ["old-shop"]);
    assert_eq!(report.deleted_categories, ["archive"]);
    assert!(!discord.server().has_place("17"));
    let places = read_places(&office.state.work.tools.store, SERVER).unwrap();
    assert_eq!(places.archive, None);

    let tasks = json!({ "id": "19", "name": "tasks", "type": 0 });
    discord.server().channels.push(tasks);
    discord.write_in("tasks", "An old task.", json!({}));
    discord.server().refuses_moves = true;
    let report = clean(&office, &discord).await.unwrap();

    assert_eq!(report.refused, [refusal("tasks")]);
    assert!(
        report.deleted_categories.is_empty(),
        "an archive it made itself isn't told of"
    );
    assert!(discord.server().channels.iter().all(|channel| channel["type"] != 4));
    let places = read_places(&office.state.work.tools.store, SERVER).unwrap();
    assert_eq!(places.archive, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn deletes_the_bare_roles_named_for_colleagues_it_has_no_record_of() {
    let mut office = WorkOffice::start_with(
        &SHOP.replace("work:\n", &format!("work:\n{NIGAR_BUILDS}")),
        Arc::new(|turn| play_good_agent(turn).boxed()),
    );
    let discord = FakeDiscord::start().await;
    prepare(&office, &discord).await.unwrap();
    let nigar = discord.server().roles[1].clone();
    assert_eq!(nigar["name"], "Nigar (Builder)");

    change_places(&office, |places| places.roles.clear());
    let config = office.workspace().join(OFFICE_CONFIG_FILE);
    let without_nigar = std::fs::read_to_string(&config).unwrap().replace(NIGAR_BUILDS, "");
    std::fs::write(&config, without_nigar).unwrap();
    office.restart().await;
    prepare(&office, &discord).await.unwrap();
    let like_nigar = |id: &str, field: &str, value: Value| {
        let mut role = nigar.clone();
        role["id"] = json!(id);
        role[field] = value;

        role
    };
    {
        let mut server = discord.server();
        server.roles.extend([
            like_nigar("40", "color", json!(3_447_003)),
            like_nigar("41", "hoist", json!(true)),
            like_nigar("42", "mentionable", json!(false)),
            like_nigar("43", "permissions", json!("1024")),
            like_nigar("44", "managed", json!(true)),
            like_nigar("45", "name", json!("Moderators")),
            like_nigar("46", "name", json!("Builder")),
        ]);
    }
    let places = read_places(&office.state.work.tools.store, SERVER).unwrap();
    let mut kept = discord.server().roles.clone();
    kept.remove(1);
    let asked = discord.requests().len();

    let report = clean(&office, &discord).await.unwrap();

    assert_eq!(
        report,
        CleanReport {
            deleted_roles: texts(&["Nigar (Builder)"]),
            ..CleanReport::default()
        }
    );
    let nigar = nigar["id"].as_str().unwrap();
    assert_eq!(
        changes_since(&discord, asked),
        [format!("DELETE /guilds/{SERVER}/roles/{nigar}")]
    );
    assert_eq!(discord.server().roles, kept);
    assert_eq!(read_places(&office.state.work.tools.store, SERVER).unwrap(), places);
    assert_eq!(clean(&office, &discord).await.unwrap(), CleanReport::default());
}

#[tokio::test(flavor = "multi_thread")]
async fn renames_the_roles_on_record_after_the_person_behind_a_colleague_changed() {
    let mut office = WorkOffice::start_with(
        &SHOP.replace("work:\n", &format!("work:\n{NIGAR_BUILDS}")),
        Arc::new(|turn| play_good_agent(turn).boxed()),
    );
    let discord = FakeDiscord::start().await;
    prepare(&office, &discord).await.unwrap();
    let config = office.workspace().join(OFFICE_CONFIG_FILE);
    let nigar_reviews = std::fs::read_to_string(&config)
        .unwrap()
        .replace(NIGAR_BUILDS, NIGAR_REVIEWS);
    std::fs::write(&config, nigar_reviews).unwrap();
    office.restart().await;
    let places = prepare(&office, &discord).await.unwrap();
    assert_eq!(
        names(&discord.server().roles),
        ["Coordinator", "Nigar (Builder)", "Reviewer", "QA"],
        "a start keeps each role under the name of who had it before"
    );
    let [builder, reviewer] = ["builder", "reviewer"].map(|colleague| places.roles[colleague].clone());
    let mut renamed_builder = discord.server().roles[1].clone();
    assert_eq!(renamed_builder["id"], json!(builder), "it is the role on record");
    renamed_builder["name"] = json!("Builder");
    discord
        .server()
        .roles
        .extend([stray_role("30", "Nigar (Builder)"), stray_role("31", "Blue")]);
    let asked = discord.requests().len();

    let report = clean(&office, &discord).await.unwrap();

    assert_eq!(
        report,
        CleanReport {
            deleted_roles: texts(&["Nigar (Builder)"]),
            renamed_roles: vec![
                renamed("Nigar (Builder)", "Builder"),
                renamed("Reviewer", "Nigar (Reviewer)"),
            ],
            ..CleanReport::default()
        }
    );
    assert_eq!(
        changes_since(&discord, asked),
        [
            format!("PATCH /guilds/{SERVER}/roles/{builder}"),
            format!("PATCH /guilds/{SERVER}/roles/{reviewer}"),
            format!("DELETE /guilds/{SERVER}/roles/30"),
        ]
    );
    {
        let server = discord.server();
        assert_eq!(
            names(&server.roles),
            ["Coordinator", "Builder", "Nigar (Reviewer)", "QA", "Blue"]
        );
        assert_eq!(
            server.roles[1], renamed_builder,
            "the role on record stays, and the rename sends nothing but the name"
        );
    }
    assert_eq!(read_places(&office.state.work.tools.store, SERVER).unwrap(), places);
    assert_eq!(clean(&office, &discord).await.unwrap(), CleanReport::default());
}

#[tokio::test(flavor = "multi_thread")]
async fn leaves_a_role_on_record_under_a_name_the_owner_gave_it() {
    let office = office();
    let discord = FakeDiscord::start().await;
    prepare(&office, &discord).await.unwrap();
    {
        let mut server = discord.server();
        server.roles[0]["name"] = json!("The planner");
        server.roles[1]["name"] = json!("Sam (Reviewer)");
    }
    let asked = discord.requests().len();

    let report = clean(&office, &discord).await.unwrap();

    assert_eq!(report, CleanReport::default());
    let changes = changes_since(&discord, asked);
    assert!(changes.is_empty(), "{changes:?}");
    assert_eq!(
        names(&discord.server().roles),
        ["The planner", "Sam (Reviewer)", "Reviewer", "QA"],
        "the office calls the builder's role by no other title than its own"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn tells_of_a_role_discord_refuses_to_rename_and_renames_it_next_time() {
    let office = office();
    let discord = FakeDiscord::start().await;
    let places = prepare(&office, &discord).await.unwrap();
    {
        let mut server = discord.server();
        server.roles[1]["name"] = json!("Sam (Builder)");
        server.roles[3]["name"] = json!("Kim (QA)");
        server.locked.push(places.roles["builder"].clone());
    }

    let report = clean(&office, &discord).await.unwrap();

    assert_eq!(report.refused, [refusal("Sam (Builder)")]);
    assert_eq!(report.renamed_roles, [renamed("Kim (QA)", "QA")], "the rest goes on");
    assert_eq!(
        names(&discord.server().roles),
        ["Coordinator", "Sam (Builder)", "Reviewer", "QA"]
    );

    discord.server().locked.clear();
    let report = clean(&office, &discord).await.unwrap();

    assert_eq!(report.renamed_roles, [renamed("Sam (Builder)", "Builder")]);
    assert!(report.refused.is_empty(), "{report:?}");
    assert_eq!(
        names(&discord.server().roles),
        ["Coordinator", "Builder", "Reviewer", "QA"]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn names_a_rename_once_when_discord_slows_a_later_one_down() {
    let office = office();
    let discord = FakeDiscord::start().await;
    let places = prepare(&office, &discord).await.unwrap();
    let store = &office.state.work.tools.store;
    let wish = CleanRequest {
        asked_at: NOON,
        place: OwnerPlace::General,
        server_id: SERVER.to_owned(),
        changed: CleanReport::default(),
    };
    keep_clean_request(store, wish).unwrap();
    {
        let mut server = discord.server();
        server.roles[1]["name"] = json!("Sam (Builder)");
        server.roles[3]["name"] = json!("Kim (QA)");
        server.slowed_roles.push(places.roles["tester"].clone());
    }
    let mut report = CleanReport::default();

    let slowed = clean_again(&office, &discord, &mut report).await;

    assert!(matches!(slowed, Err(SendError::NotBefore { .. })), "{slowed:?}");
    let begun = CleanReport {
        renamed_roles: vec![renamed("Sam (Builder)", "Builder")],
        ..CleanReport::default()
    };
    assert_eq!(report, begun, "what the try renamed before it was slowed down");
    assert_eq!(
        read_clean_request(store).unwrap().map(|wish| wish.changed),
        Some(begun),
        "the rename is kept with the owner's wish at once"
    );

    discord.server().slowed_roles.clear();
    clean_again(&office, &discord, &mut report).await.unwrap();

    assert_eq!(
        report.renamed_roles,
        [renamed("Sam (Builder)", "Builder"), renamed("Kim (QA)", "QA")],
        "the last try adds what it renamed, and names nothing twice"
    );
    assert_eq!(
        names(&discord.server().roles),
        ["Coordinator", "Builder", "Reviewer", "QA"]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn tells_of_a_role_discord_refuses_to_delete_and_deletes_it_next_time() {
    let office = office();
    let discord = FakeDiscord::start().await;
    prepare(&office, &discord).await.unwrap();
    {
        let mut server = discord.server();
        server.roles.push(stray_role("30", "Sam (Builder)"));
        server.refuses_deletes = true;
    }

    let report = clean(&office, &discord).await.unwrap();

    assert_eq!(report.refused, [refusal("Sam (Builder)")]);
    assert!(report.deleted_roles.is_empty(), "{report:?}");
    assert_eq!(discord.server().roles.len(), 5);

    discord.server().refuses_deletes = false;
    let report = clean(&office, &discord).await.unwrap();

    assert_eq!(report.deleted_roles, ["Sam (Builder)"]);
    assert!(report.refused.is_empty(), "{report:?}");
    assert_eq!(
        names(&discord.server().roles),
        ["Coordinator", "Builder", "Reviewer", "QA"]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn leaves_the_roles_alone_while_a_repository_cant_be_read() {
    let mut office = WorkOffice::start_home(Arc::new(|turn| play_good_agent(turn).boxed()));
    let discord = FakeDiscord::start().await;
    prepare(&office, &discord).await.unwrap();
    {
        let mut server = discord.server();
        server.roles[0]["name"] = json!("Sam (Coordinator)");
        server.roles.push(stray_role("30", "Sam (Builder)"));
    }
    let places = read_places(&office.state.work.tools.store, SERVER).unwrap();
    assert_eq!(
        discord.server().roles[0]["id"],
        json!(places.roles["coordinator"]),
        "the role named for a former colleague is on record"
    );
    let home = office.root().canonicalize().unwrap().join("home");
    std::fs::write(home.join("repos/blog").join(OFFICE_CONFIG_FILE), "work: [").unwrap();
    office.restart().await;
    assert!(!office.state.work.tools.projects().are_all);
    let asked = discord.requests().len();

    let report = clean(&office, &discord).await.unwrap();

    assert_eq!(report, CleanReport::default());
    let requests = discord.requests();
    assert!(
        requests[asked..].iter().all(|request| !request.contains("/roles")),
        "{requests:?}"
    );
    assert_eq!(read_places(&office.state.work.tools.store, SERVER).unwrap(), places);
    let server = discord.server();
    assert_eq!(server.roles.len(), 5);
    assert_eq!(server.roles[0]["name"], "Sam (Coordinator)");
}
