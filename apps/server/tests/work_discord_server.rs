mod support;

use std::sync::Arc;
use std::time::Duration;

use agent_office::work::chat::post_due_notes::post_due_notes;
use agent_office::work::discord::discord_client::DiscordClient;
use agent_office::work::discord::server::constants::{GENERAL_TOPIC, IDEAS_TOPIC};
use agent_office::work::discord::server::office_mark::OfficeMark;
use agent_office::work::discord::server::prepare_server::prepare_server;
use agent_office::work::discord::server::read_own_mark::read_own_mark;
use agent_office::work::discord::server::read_server_user::read_server_user;
use agent_office::work::discord::server::server_places::ServerPlaces;
use agent_office::work::discord::server::server_user::ServerUser;
use agent_office::work::owner::owner_note::OwnerNote;
use futures_util::FutureExt;
use serde_json::{Value, json};
use tokio::task::JoinHandle;

use support::connect_bot::connect_bot;
use support::constants::OFFICE_CONFIG_FILE;
use support::fake_discord::{BOT_TOKEN, FakeDiscord};
use support::fake_server::{SERVER, SERVER_NAME};
use support::play_good_agent::play_good_agent;
use support::until::until;
use support::work_office::WorkOffice;

const OTHER_MARK: &str = "Used by the office “Blog office” (other-id).";

fn office() -> WorkOffice {
    WorkOffice::start(Arc::new(|turn| play_good_agent(turn).boxed()))
}

fn client(discord: &FakeDiscord) -> DiscordClient {
    DiscordClient::new(reqwest::Client::new(), &discord.address, BOT_TOKEN)
}

async fn prepare(office: &WorkOffice, discord: &FakeDiscord) -> Option<ServerPlaces> {
    prepare_server(&office.state.work.tools, &client(discord), SERVER)
        .await
        .ok()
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

/// Waits until the bot ended by itself, as it does when it holds back.
async fn until_it_ends(bot: JoinHandle<()>) {
    tokio::time::timeout(Duration::from_secs(10), bot)
        .await
        .expect("the bot holds back and ends")
        .unwrap();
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
    let discord = FakeDiscord::start().await;
    let topic = format!("{GENERAL_TOPIC}\n{OTHER_MARK}");
    discord.server().channels = vec![json!({ "id": "1", "name": "general", "type": 0, "topic": topic })];

    until_it_ends(connect_bot(&office, &discord)).await;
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
    until_it_ends(connect_bot(&office, &discord)).await;
    assert!(
        office.state.work.tools.store.notes().unwrap().is_empty(),
        "it isn't asked again"
    );

    let requests = discord.requests();
    assert!(
        requests.iter().all(|request| request.starts_with("GET ")),
        "{requests:?}"
    );
    assert!(discord.introductions().is_empty(), "the bot never connects");
    assert_eq!(discord.server().channels.len(), 1);
    assert_eq!(topic_of_general(&discord), topic);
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
