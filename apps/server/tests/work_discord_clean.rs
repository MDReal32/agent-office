mod support;

use std::sync::Arc;
use std::time::Duration;

use agent_office::work::discord::discord_client::DiscordClient;
use agent_office::work::discord::server::clean_request::CleanRequest;
use agent_office::work::discord::server::constants::GENERAL_TOPIC;
use agent_office::work::discord::server::prepare_server::prepare_server;
use agent_office::work::discord::server::read_clean_request::read_clean_request;
use agent_office::work::discord::server::read_places::read_places;
use agent_office::work::messages::answer_plain_messages::answer_plain_messages;
use agent_office::work::owner::note_kind::NoteKind;
use agent_office::work::owner::owner_note::OwnerNote;
use agent_office::work::owner::owner_place::OwnerPlace;
use futures_util::FutureExt;
use serde_json::{Value, json};

use support::connect_bot::connect_bot;
use support::fake_discord::{BOT_TOKEN, FakeDiscord};
use support::fake_server::SERVER;
use support::play_good_agent::play_good_agent;
use support::until::until;
use support::work_office::{NOON, WorkOffice};

const CLEANING: &str = "Okay, I'm cleaning the Discord server. Empty channels and categories go, and channels with messages move into “archive”. I'll tell you what changed.";
const VOICE_LEFTOVERS: &str = "Deleted as empty: “General” and “Voice Channels”.";

fn office() -> WorkOffice {
    WorkOffice::start(Arc::new(|turn| play_good_agent(turn).boxed()))
}

fn shop() -> OwnerPlace {
    OwnerPlace::Project("shop".to_owned())
}

/// Everything the owner is to be told, taken off the list.
fn take_notes(office: &WorkOffice) -> Vec<OwnerNote> {
    let store = &office.state.work.tools.store;
    let notes = store.notes().unwrap();
    store
        .remove_notes(&notes.iter().map(|note| note.id).collect::<Vec<_>>())
        .unwrap();

    notes
}

/// Has the owner write in a place, and answers what the office tells them right away.
async fn write(office: &WorkOffice, place: &OwnerPlace, text: &str) -> Vec<OwnerNote> {
    let work = &office.state.work;
    work.receive(&uuid::Uuid::new_v4().to_string(), place, text, &[])
        .unwrap();
    answer_plain_messages(work).await.unwrap();

    take_notes(office)
}

/// Each note as where it goes and what it says.
fn said(notes: &[OwnerNote]) -> Vec<(OwnerPlace, &str)> {
    notes
        .iter()
        .map(|note| {
            assert_eq!(note.kind, NoteKind::Reply, "{note:?}");
            (note.place.clone(), note.text.as_str())
        })
        .collect()
}

fn request(office: &WorkOffice) -> Option<CleanRequest> {
    read_clean_request(&office.state.work.tools.store).unwrap()
}

/// Waits until the clean the owner asked for is done, and answers what they were told meanwhile.
async fn until_reported(office: &WorkOffice) -> Vec<OwnerNote> {
    until("the clean is done", || request(office).is_none()).await;

    take_notes(office)
}

/// A server the office prepared, with Discord's “Voice Channels” (11) and its voice channel (12) left
/// in it.
async fn server_with_voice_leftovers(office: &WorkOffice) -> FakeDiscord {
    let discord = FakeDiscord::start().await;
    let client = DiscordClient::new(reqwest::Client::new(), &discord.address, BOT_TOKEN);
    prepare_server(&office.state.work.tools, &client, SERVER).await.unwrap();
    discord.server().channels.extend([
        json!({ "id": "11", "name": "Voice Channels", "type": 4 }),
        json!({ "id": "12", "name": "General", "type": 2, "parent_id": "11" }),
    ]);

    discord
}

#[tokio::test(flavor = "multi_thread")]
async fn cleans_the_server_on_the_owners_word_and_tells_what_changed_where_they_asked() {
    let office = office();
    let discord = server_with_voice_leftovers(&office).await;
    {
        let mut server = discord.server();
        server.channels.extend([
            json!({ "id": "13", "name": "tasks", "type": 0 }),
            json!({ "id": "14", "name": "staff", "type": 0 }),
        ]);
        server.locked.push("14".to_owned());
        server.roles.push(json!({
            "id": "30",
            "name": "Sam (Builder)",
            "permissions": "0",
            "mentionable": true,
            "managed": false,
            "color": 0,
            "hoist": false
        }));
    }
    discord.write_in("tasks", "An old task.", json!({}));
    discord.write_in("staff", "Pay day.", json!({}));
    office.state.work.tools.chat.join_discord();

    let replies = write(&office, &shop(), "Please clean up the Discord server now").await;
    let bot = connect_bot(&office, &discord);

    assert_eq!(said(&replies), [(shop(), CLEANING)]);
    let report = until_reported(&office).await;
    bot.abort();
    assert_eq!(
        said(&report),
        [(
            shop(),
            "Deleted as empty: “General” and “Voice Channels”.\n\
            Moved into “archive” with all messages: “tasks”.\n\
            Deleted roles nobody in the office has: “Sam (Builder)”.\n\
            Discord refused: “staff” (Discord answered 403 Forbidden: Missing Permissions).\n\
            Nothing with messages was deleted; you can delete “archive” yourself."
        )]
    );
    let places = read_places(&office.state.work.tools.store, SERVER).unwrap();
    let own = [
        places.general_channel.clone().unwrap(),
        places.project_channels["shop"].clone(),
        places.ideas_channel.clone().unwrap(),
    ];
    {
        let server = discord.server();
        assert!(!server.has_place("11") && !server.has_place("12"));
        assert!(own.iter().all(|id| server.has_place(id)), "the office's own stay");
        assert_eq!(server.channel("tasks")["parent_id"], json!(places.archive.unwrap()));
        assert_eq!(
            server.channel("staff")["parent_id"],
            Value::Null,
            "the refused one stays"
        );
        assert!(server.roles.iter().all(|role| role["id"] != "30"));
    }
    assert_eq!(
        discord.words_in("13"),
        [("the owner".to_owned(), "An old task.".to_owned())]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn says_there_is_nothing_to_clean_while_discord_isnt_connected() {
    let office = office();

    let replies = write(&office, &shop(), "clean the server").await;

    assert_eq!(
        said(&replies),
        [(
            shop(),
            "Discord isn't connected in this run, so there is nothing to clean."
        )]
    );
    assert_eq!(request(&office), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn doesnt_clean_a_server_it_keeps_off() {
    let office = office();
    let discord = FakeDiscord::start().await;
    let topic = format!("{GENERAL_TOPIC}\nUsed by the office “Blog office” (other-id).");
    discord.server().channels = vec![json!({ "id": "1", "name": "general", "type": 0, "topic": topic })];
    let bot = connect_bot(&office, &discord);
    until("the bot keeps off the server and asks", || {
        let is_held = office.state.work.tools.server_hold.held().is_some();

        is_held && !office.state.work.tools.store.notes().unwrap().is_empty()
    })
    .await;
    take_notes(&office);
    let asked = discord.requests();

    let replies = write(&office, &OwnerPlace::General, "Почисти сервер!").await;

    assert_eq!(
        said(&replies),
        [(
            OwnerPlace::General,
            "I keep off this Discord server until you answer about it, so I don't clean it."
        )]
    );
    assert_eq!(request(&office), None);
    tokio::time::sleep(Duration::from_millis(500)).await;
    bot.abort();
    assert_eq!(discord.requests(), asked, "nothing is asked of Discord");
    assert_eq!(discord.server().channels.len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn waits_for_discord_and_cleans_once_however_often_it_is_asked() {
    let office = office();
    let discord = server_with_voice_leftovers(&office).await;
    discord.go_down();
    let bot = connect_bot(&office, &discord);

    let first = write(&office, &shop(), "clean the server").await;
    office.pass_time(60);
    let second = write(&office, &OwnerPlace::General, "Clean up Discord, please.").await;

    assert_eq!(said(&first), [(shop(), CLEANING)]);
    assert_eq!(said(&second), [(OwnerPlace::General, CLEANING)]);
    let kept = CleanRequest {
        asked_at: NOON,
        place: shop(),
    };
    assert_eq!(request(&office), Some(kept), "the first wish stays as it was");
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(
        discord.server().has_place("12"),
        "nothing is cleaned while Discord is down"
    );

    discord.come_back();
    let report = until_reported(&office).await;
    assert_eq!(said(&report), [(shop(), VOICE_LEFTOVERS)]);
    tokio::time::sleep(Duration::from_millis(500)).await;
    bot.abort();
    assert!(take_notes(&office).is_empty(), "the server is cleaned once");
}

#[tokio::test(flavor = "multi_thread")]
async fn cleans_after_a_restart_what_the_owner_asked_for_before() {
    let mut office = office();
    let discord = server_with_voice_leftovers(&office).await;
    office.state.work.tools.chat.join_discord();

    let replies = write(&office, &shop(), "Serveri təmizlə").await;
    office.restart().await;

    assert_eq!(said(&replies), [(shop(), CLEANING)]);
    assert_eq!(request(&office).map(|request| request.place), Some(shop()));
    assert!(discord.server().has_place("12"));
    let bot = connect_bot(&office, &discord);
    let report = until_reported(&office).await;
    bot.abort();
    assert_eq!(said(&report), [(shop(), VOICE_LEFTOVERS)]);
    assert!(!discord.server().has_place("12"));
}

#[tokio::test(flavor = "multi_thread")]
async fn tells_once_what_kept_discord_from_cleaning() {
    let office = office();
    let discord = FakeDiscord::start().await;
    let bot = connect_bot(&office, &discord);
    until("the server is ready", || {
        read_places(&office.state.work.tools.store, SERVER).unwrap().roles.len() == 4
    })
    .await;
    discord.server().lacks_bot = true;
    discord.go_down();

    let replies = write(&office, &shop(), "clean discord").await;
    discord.come_back();
    let report = until_reported(&office).await;
    bot.abort();

    assert_eq!(said(&replies), [(shop(), CLEANING)]);
    assert_eq!(
        said(&report),
        [(
            shop(),
            "I couldn't clean the Discord server: Discord answered 403 Forbidden: Missing Access. Write “clean the server” to try again."
        )]
    );
}
