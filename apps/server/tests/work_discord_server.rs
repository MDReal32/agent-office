mod support;

use std::sync::Arc;

use agent_office::work::discord::discord_client::DiscordClient;
use agent_office::work::discord::server::prepare_server::prepare_server;
use agent_office::work::discord::server::server_places::ServerPlaces;
use futures_util::FutureExt;
use serde_json::{Value, json};

use support::constants::OFFICE_CONFIG_FILE;
use support::fake_discord::{BOT_TOKEN, FakeDiscord};
use support::fake_server::SERVER;
use support::play_good_agent::play_good_agent;
use support::work_office::WorkOffice;

fn office() -> WorkOffice {
    WorkOffice::start(Arc::new(|turn| play_good_agent(turn).boxed()))
}

async fn prepare(office: &WorkOffice, discord: &FakeDiscord) -> Option<ServerPlaces> {
    let client = DiscordClient::new(reqwest::Client::new(), &discord.address, BOT_TOKEN);

    prepare_server(&office.state.work.tools, &client, SERVER).await.ok()
}

fn names(things: &[Value]) -> Vec<&str> {
    things.iter().map(|thing| thing["name"].as_str().unwrap()).collect()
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
