mod support;

use std::sync::Arc;

use agent_office::work::discord::discord_client::DiscordClient;
use agent_office::work::discord::server::prepare_server::prepare_server;
use agent_office::work::discord::server::server_places::ServerPlaces;
use futures_util::FutureExt;
use serde_json::{Value, json};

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
        json!({ "id": "2", "name": "tasks", "type": 0 }),
        json!({ "id": "3", "name": "ideas", "type": 0 }),
    ];
    discord.server().webhooks = vec![json!({ "id": "5", "token": "not ours", "user": { "id": "another bot" } })];
    discord.server().roles = vec![json!({ "id": "4", "name": "Builder", "managed": true })];

    let places = prepare(&office, &discord).await.unwrap();

    let server = discord.server();
    assert_eq!(names(&server.channels), ["general", "tasks", "ideas", "ideas"]);
    let forum = &server.channels[3];
    assert_eq!(forum["type"], 15);
    assert_eq!(
        names(forum["available_tags"].as_array().unwrap()),
        ["Approved", "Rejected"]
    );
    assert_eq!(
        names(&server.roles),
        ["Builder", "Coordinator", "Builder", "Reviewer", "QA"]
    );
    assert!(server.roles[1..].iter().all(|role| role["permissions"] == "0"));
    assert_eq!(server.webhooks.len(), 2);
    assert_eq!(places.tasks_channel.as_deref(), Some("2"));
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
        server.channels[1]["name"] = json!("wishes");
        server.roles[0]["name"] = json!("The planner");
        server.changes
    };
    office.restart().await;
    let second = prepare(&office, &discord).await.unwrap();

    assert_eq!(first, second);
    assert_eq!(discord.server().changes, changes);
    assert_eq!(discord.server().channels.len(), 2);
}
