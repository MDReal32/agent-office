mod support;

use std::sync::Arc;
use std::time::Duration;

use agent_office::work::discord::discord_client::DiscordClient;
use agent_office::work::discord::server::answer_clean_request::answer_clean_request;
use agent_office::work::discord::server::clean_ending::CleanEnding;
use agent_office::work::discord::server::clean_on_request::clean_on_request;
use agent_office::work::discord::server::clean_report::CleanReport;
use agent_office::work::discord::server::clean_request::CleanRequest;
use agent_office::work::discord::server::constants::GENERAL_TOPIC;
use agent_office::work::discord::server::keep_clean_request::keep_clean_request;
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
const KEEPS_OFF: &str = "I keep off this Discord server until you answer about it, so I don't clean it.";
const OTHER_MARK: &str = "Used by the office “Blog office” (other-id).";
const BEGUN_ELSEWHERE: &str = "I didn't finish cleaning the Discord server, because the office is on another one now. Write “clean the server” to clean this one.\n\
    Deleted as empty: “lobby”.";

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

/// Keeps a wish the owner wrote in the shop's channel for a server the office was on before, whose
/// clean deleted a channel there before it stopped.
fn keep_wish_begun_elsewhere(office: &WorkOffice) {
    let begun = CleanRequest {
        asked_at: NOON,
        place: shop(),
        server_id: "an-earlier-server".to_owned(),
        changed: CleanReport {
            deleted_channels: vec!["lobby".to_owned()],
            ..CleanReport::default()
        },
    };
    keep_clean_request(&office.state.work.tools.store, begun).unwrap();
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

/// That server with an old `tasks` channel (13) that holds a message, while Discord slows the bot down
/// whenever it moves a channel. So a clean deletes the voice channel and then can't go on.
async fn server_that_slows_the_clean_down(office: &WorkOffice) -> FakeDiscord {
    let discord = server_with_voice_leftovers(office).await;
    {
        let mut server = discord.server();
        server.channels.push(json!({ "id": "13", "name": "tasks", "type": 0 }));
        server.slows_moves = true;
    }
    discord.write_in("tasks", "An old task.", json!({}));

    discord
}

/// Waits until a try of the clean got as far as the move of `tasks`, which ends it early.
async fn until_slowed_down(discord: &FakeDiscord) {
    until("a try of the clean ended early", || {
        discord.requests().iter().any(|request| request == "PATCH /channels/13")
    })
    .await;
}

/// Has another office mark the server's `general`, as it does when it starts to use the server.
fn mark_for_another_office(discord: &FakeDiscord) {
    let mut server = discord.server();
    let general = server
        .channels
        .iter_mut()
        .find(|channel| channel["name"] == "general")
        .unwrap();
    general["topic"] = json!(format!("{GENERAL_TOPIC}\n{OTHER_MARK}"));
}

/// A server whose `general` (1) carries another office's mark, with an empty channel of the owner's (4).
async fn server_of_another_office() -> FakeDiscord {
    let discord = FakeDiscord::start().await;
    let topic = format!("{GENERAL_TOPIC}\n{OTHER_MARK}");
    discord.server().channels = vec![
        json!({ "id": "1", "name": "general", "type": 0, "topic": topic }),
        json!({ "id": "4", "name": "random", "type": 0, "topic": "The owner's own." }),
    ];

    discord
}

/// Waits until the bot keeps off the server and asked the owner about it.
async fn until_held_and_asked(office: &WorkOffice) {
    until("the bot keeps off the server and asks", || {
        let tools = &office.state.work.tools;
        let is_asked = tools.store.notes().unwrap().iter().any(is_question);

        tools.server_hold.held().is_some() && is_asked
    })
    .await;
}

fn is_question(note: &OwnerNote) -> bool {
    note.kind == NoteKind::Question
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
        server.roles[1]["name"] = json!("Sam (Builder)");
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
    office.state.work.tools.chat.join_discord(SERVER);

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
            Renamed roles: “Sam (Builder)” to “Builder”.\n\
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
        assert_eq!(server.roles[1]["id"], json!(places.roles["builder"]));
        assert_eq!(
            server.roles[1]["name"], "Builder",
            "the builder's own role has today's name"
        );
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
    let discord = server_of_another_office().await;
    let bot = connect_bot(&office, &discord);
    until_held_and_asked(&office).await;
    take_notes(&office);
    let asked = discord.requests();

    let replies = write(&office, &OwnerPlace::General, "Почисти сервер!").await;

    assert_eq!(said(&replies), [(OwnerPlace::General, KEEPS_OFF)]);
    assert_eq!(request(&office), None);
    tokio::time::sleep(Duration::from_millis(500)).await;
    bot.abort();
    assert_eq!(discord.requests(), asked, "nothing is asked of Discord");
    assert_eq!(discord.server().channels.len(), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn drops_a_wish_from_before_it_knew_to_keep_off_the_server() {
    let office = office();
    let discord = server_of_another_office().await;
    office.state.work.tools.chat.join_discord(SERVER);

    let replies = write(&office, &shop(), "clean the server").await;
    let bot = connect_bot(&office, &discord);
    until_held_and_asked(&office).await;

    assert_eq!(said(&replies), [(shop(), CLEANING)]);
    assert_eq!(request(&office), None, "the wish is put away");
    let (asked, told): (Vec<_>, Vec<_>) = take_notes(&office).into_iter().partition(is_question);
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(said(&told), [(shop(), KEEPS_OFF)]);

    let answers = write(&office, &OwnerPlace::General, "Continue here.").await;
    until("the server is the office's own", || {
        let places = read_places(&office.state.work.tools.store, SERVER).unwrap();

        places.ideas_channel.is_some() && places.roles.len() == 4
    })
    .await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    bot.abort();

    assert_eq!(answers.len(), 1, "{answers:?}");
    assert_eq!(
        said(&take_notes(&office)),
        [(
            OwnerPlace::General,
            "The channels of the office “Blog office” are in the category “Blog office” now, with all their messages. I'm making my own beside them."
        )],
        "no clean is told of"
    );
    assert!(discord.server().has_place("4"), "the owner's empty channel stays");
    let deletes = discord
        .requests()
        .into_iter()
        .filter(|request| request.starts_with("DELETE "));
    assert_eq!(deletes.count(), 0, "nothing is cleaned");
}

#[tokio::test(flavor = "multi_thread")]
async fn doesnt_clean_another_server_than_the_one_the_owner_meant() {
    let mut office = office();
    let discord = server_with_voice_leftovers(&office).await;
    office.state.work.tools.chat.join_discord("an-earlier-server");

    let replies = write(&office, &shop(), "clean the server").await;
    office.restart().await;
    let bot = connect_bot(&office, &discord);
    let told = until_reported(&office).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    bot.abort();

    assert_eq!(said(&replies), [(shop(), CLEANING)]);
    assert_eq!(
        said(&told),
        [(
            shop(),
            "I didn't clean the Discord server, because the office is on another one now. Write “clean the server” to clean this one."
        )]
    );
    assert!(take_notes(&office).is_empty(), "it is told once");
    assert!(discord.server().has_place("12"), "nothing is cleaned");
    let deletes = discord
        .requests()
        .into_iter()
        .filter(|request| request.starts_with("DELETE "));
    assert_eq!(deletes.count(), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn tells_what_a_clean_changed_in_the_server_the_office_was_on_before() {
    let office = office();
    let discord = server_with_voice_leftovers(&office).await;
    keep_wish_begun_elsewhere(&office);

    let bot = connect_bot(&office, &discord);
    let told = until_reported(&office).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    bot.abort();

    assert_eq!(said(&told), [(shop(), BEGUN_ELSEWHERE)]);
    assert!(take_notes(&office).is_empty(), "it is told once");
    assert!(discord.server().has_place("12"), "nothing is cleaned");
}

#[tokio::test(flavor = "multi_thread")]
async fn tells_what_a_clean_changed_elsewhere_when_it_keeps_off_this_server() {
    let office = office();
    let discord = server_of_another_office().await;
    keep_wish_begun_elsewhere(&office);

    let bot = connect_bot(&office, &discord);
    until_held_and_asked(&office).await;
    bot.abort();

    assert_eq!(request(&office), None, "the wish is put away");
    let (questions, told): (Vec<_>, Vec<_>) = take_notes(&office).into_iter().partition(is_question);
    assert_eq!(questions.len(), 1, "{questions:?}");
    assert_eq!(
        said(&told),
        [(shop(), BEGUN_ELSEWHERE)],
        "nothing changed in the server it keeps off"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn tells_how_a_wish_for_another_server_ended_before_it_takes_a_new_one() {
    let office = office();
    keep_wish_begun_elsewhere(&office);
    office.pass_time(60);
    office.state.work.tools.chat.join_discord(SERVER);

    let replies = write(&office, &OwnerPlace::General, "clean the server").await;

    assert_eq!(
        said(&replies),
        [(shop(), BEGUN_ELSEWHERE), (OwnerPlace::General, CLEANING)]
    );
    let kept = CleanRequest {
        asked_at: NOON + 60,
        place: OwnerPlace::General,
        server_id: SERVER.to_owned(),
        changed: CleanReport::default(),
    };
    assert_eq!(request(&office), Some(kept));
}

#[tokio::test(flavor = "multi_thread")]
async fn looks_for_a_wish_only_once_a_new_one_is_kept_in_the_place_of_one_left_over() {
    let office = office();
    let discord = server_with_voice_leftovers(&office).await;
    let client = DiscordClient::new(reqwest::Client::new(), &discord.address, BOT_TOKEN);
    let work = office.state.work.clone();
    keep_wish_begun_elsewhere(&office);
    let left_over = request(&office).unwrap();
    let new = CleanRequest {
        asked_at: NOON + 60,
        place: OwnerPlace::General,
        server_id: SERVER.to_owned(),
        changed: CleanReport::default(),
    };

    let cleaning = work.tools.server_hold.unless_held(|| {
        let bot = work.clone();
        let cleaning = tokio::spawn(async move { clean_on_request(&bot.tools, &client, SERVER).await });
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(request(&office), Some(left_over.clone()), "the bot waits");
        answer_clean_request(&work.tools, left_over, CleanEnding::OtherServer);
        keep_clean_request(&work.tools.store, new).unwrap();

        cleaning
    });
    cleaning.unwrap().await.unwrap();

    assert_eq!(
        said(&take_notes(&office)),
        [(shop(), BEGUN_ELSEWHERE), (OwnerPlace::General, VOICE_LEFTOVERS)],
        "each wish is answered once"
    );
    assert_eq!(request(&office), None);
    assert!(!discord.server().has_place("12"), "the new wish is carried out");
}

#[tokio::test(flavor = "multi_thread")]
async fn starts_no_clean_for_a_message_that_names_a_project() {
    let office = office();
    office.state.work.tools.chat.join_discord(SERVER);

    let about_shop = write(&office, &OwnerPlace::General, "clean the shop server").await;
    let for_shop = write(&office, &OwnerPlace::General, "shop: clean up the server").await;

    assert!(about_shop.is_empty(), "it is left to the coordinator: {about_shop:?}");
    assert_eq!(request(&office), None);
    let features = office.state.work.tools.store.features().unwrap();
    let asked: Vec<(&str, &str)> = features
        .iter()
        .map(|feature| (feature.project.as_str(), feature.request.as_str()))
        .collect();
    assert_eq!(asked, [("shop", "clean up the server")], "it is a task for the shop");
    assert_eq!(for_shop.len(), 1, "{for_shop:?}");
    assert_ne!(for_shop[0].text, CLEANING);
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
        server_id: SERVER.to_owned(),
        changed: CleanReport::default(),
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
    office.state.work.tools.chat.join_discord(SERVER);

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
async fn tells_what_every_try_changed_also_those_before_a_restart() {
    let mut office = office();
    let discord = server_that_slows_the_clean_down(&office).await;
    office.state.work.tools.chat.join_discord(SERVER);

    let replies = write(&office, &shop(), "clean the server").await;
    let bot = connect_bot(&office, &discord);
    until_slowed_down(&discord).await;
    bot.abort();
    assert!(bot.await.unwrap_err().is_cancelled());
    office.restart().await;

    assert_eq!(said(&replies), [(shop(), CLEANING)]);
    assert_eq!(
        request(&office).map(|request| request.changed.deleted_channels),
        Some(vec!["General".to_owned()]),
        "what the first try changed is kept with the wish"
    );
    assert!(
        take_notes(&office).is_empty(),
        "nothing is told before the clean is done"
    );
    assert!(
        !discord.server().has_place("12"),
        "the voice channel went in the first try"
    );
    assert_eq!(discord.server().channel("tasks")["parent_id"], Value::Null);
    discord.server().slows_moves = false;
    let bot = connect_bot(&office, &discord);
    let report = until_reported(&office).await;
    bot.abort();
    assert_eq!(
        said(&report),
        [(
            shop(),
            "Deleted as empty: “General” and “Voice Channels”.\n\
            Moved into “archive” with all messages: “tasks”.\n\
            Nothing with messages was deleted; you can delete “archive” yourself."
        )]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn tells_what_changed_before_discord_kept_it_from_finishing() {
    let office = office();
    let discord = server_that_slows_the_clean_down(&office).await;
    office.state.work.tools.chat.join_discord(SERVER);

    let replies = write(&office, &shop(), "clean the server").await;
    let bot = connect_bot(&office, &discord);
    until_slowed_down(&discord).await;
    discord.server().lacks_bot = true;
    let report = until_reported(&office).await;
    bot.abort();

    assert_eq!(said(&replies), [(shop(), CLEANING)]);
    assert_eq!(
        said(&report),
        [(
            shop(),
            "I couldn't finish cleaning the Discord server: Discord answered 403 Forbidden: Missing Access. Write “clean the server” to try again.\n\
            Deleted as empty: “General”."
        )]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn tells_what_a_clean_changed_before_another_office_took_the_server() {
    let mut office = office();
    let discord = server_that_slows_the_clean_down(&office).await;
    office.state.work.tools.chat.join_discord(SERVER);

    write(&office, &shop(), "clean the server").await;
    let bot = connect_bot(&office, &discord);
    until_slowed_down(&discord).await;
    bot.abort();
    assert!(bot.await.unwrap_err().is_cancelled());
    mark_for_another_office(&discord);
    office.restart().await;
    let asked = discord.requests().len();
    let bot = connect_bot(&office, &discord);
    until_held_and_asked(&office).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    bot.abort();

    assert_eq!(request(&office), None, "the wish is put away");
    let (questions, told): (Vec<_>, Vec<_>) = take_notes(&office).into_iter().partition(is_question);
    assert_eq!(questions.len(), 1, "{questions:?}");
    assert_eq!(
        said(&told),
        [(
            shop(),
            "I keep off this Discord server until you answer about it, so I didn't finish cleaning it.\n\
            Deleted as empty: “General”."
        )]
    );
    let changes: Vec<String> = discord.requests()[asked..]
        .iter()
        .filter(|request| !request.starts_with("GET "))
        .cloned()
        .collect();
    assert!(changes.is_empty(), "the clean doesn't go on: {changes:?}");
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
