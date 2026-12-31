#[path = "../../../apps/server/tests/support/mod.rs"]
mod support;

mod category_limit;

use std::sync::Arc;
use std::time::Duration;

use agent_office::work::discord::discord_client::DiscordClient;
use agent_office::work::discord::server::prepare_server::prepare_server;
use agent_office::work::discord::server::read_places::read_places;
use agent_office::work::messages::attend_messages::attend_messages;
use agent_office::work::owner::owner_place::OwnerPlace;
use futures_util::FutureExt;
use serde_json::{Value, json};
use tokio::task::JoinHandle;

use category_limit::{CATEGORY_IS_FULL, CATEGORY_LIMIT, limit_categories};
use support::connect_bot::connect_bot;
use support::fake_discord::{BOT_TOKEN, FakeDiscord};
use support::fake_server::{BOT_ID, SERVER};
use support::play_good_agent::play_good_agent;
use support::scripted_claude::Script;
use support::scripted_turn::ScriptedTurn;
use support::until::until;
use support::work_office::{SHOP, WorkOffice};

const CLEANING: &str = "Okay, I'm cleaning the Discord server. Empty channels and categories go, and channels with messages move into “archive”. I'll tell you what changed.";
const NOTHING_CHANGED: &str = "The Discord server holds only what the office uses; nothing changed.";
const ARCHIVE_STAYS: &str = "Nothing with messages was deleted; you can delete “archive” yourself.";

/// Who answers the owner in the office's chat.
const COORDINATOR: &str = "pm-coordinator";

/// What the coordinator's model says to anything the office doesn't answer by itself.
const MODEL_ANSWER: &str = "I leave everything as it is.";

/// An office that works on the shop by itself, reads what its owner writes and answers at once. Its
/// coordinator's model answers whatever reaches it, so nothing the owner wrote stays open.
fn office() -> WorkOffice {
    let config = format!("{SHOP}  owner-chat:\n    wait-for-more-seconds: 0\n");
    let script: Script = Arc::new(|turn: ScriptedTurn| {
        async move {
            if turn.is_for_the_coordinator() {
                return Some(json!(MODEL_ANSWER));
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

/// A Discord server that holds what the office made for itself there, and nothing else.
async fn prepared_server(office: &WorkOffice) -> FakeDiscord {
    let discord = FakeDiscord::start().await;
    let client = DiscordClient::new(reqwest::Client::new(), &discord.address, BOT_TOKEN);
    prepare_server(&office.state.work.tools, &client, SERVER).await.unwrap();

    discord
}

/// Has the office's bot come into the server, and waits until it hears what is written there.
async fn listen(office: &WorkOffice, discord: &FakeDiscord) -> JoinHandle<()> {
    let known = discord.introductions().len();
    let bot = connect_bot(office, discord);
    until("the bot listens", || discord.introductions().len() > known).await;
    settle().await;

    bot
}

/// Long enough for everything that is on its way to arrive.
async fn settle() {
    tokio::time::sleep(Duration::from_millis(400)).await;
}

/// Long enough for a clean nobody asked for to be done and told.
async fn wait_for_more() {
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Waits until the bot sent `count` messages in the channel after the first `known`, and answers
/// everything it sent there since.
async fn until_sent(discord: &FakeDiscord, channel: &str, known: usize, count: usize) -> Vec<String> {
    until(&format!("the bot wrote {count} times in {channel}"), || {
        discord.sent_in(channel).len() >= known + count
    })
    .await;
    settle().await;

    discord.sent_in(channel).split_off(known)
}

/// A role shaped like one the office makes for a colleague, with the rights Discord counts in `permissions`.
fn colleagues_role(id: &str, name: &str, permissions: &str) -> Value {
    json!({
        "id": id,
        "name": name,
        "permissions": permissions,
        "mentionable": true,
        "managed": false,
        "color": 0,
        "hoist": false
    })
}

/// What Discord's server holds that the office doesn't use: “tasks” (13), which gets a message, and
/// the empty “notes” (14).
fn leftovers() -> [Value; 2] {
    [
        json!({ "id": "13", "name": "tasks", "type": 0 }),
        json!({ "id": "14", "name": "notes", "type": 0 }),
    ]
}

/// What the office tells after it cleaned the `leftovers`.
fn leftovers_report() -> String {
    format!(
        "Deleted as empty: “notes”.\n\
        Moved into “archive” with all messages: “tasks”.\n\
        {ARCHIVE_STAYS}"
    )
}

fn held_by(discord: &FakeDiscord, category: &str) -> usize {
    discord
        .server()
        .channels
        .iter()
        .filter(|channel| channel["parent_id"] == category)
        .count()
}

/// Every category named “archive” that the server holds.
fn archives(discord: &FakeDiscord) -> Vec<Value> {
    discord
        .server()
        .channels
        .iter()
        .filter(|channel| channel["name"] == "archive" && channel["type"] == 4)
        .cloned()
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_and_reports_in_the_projects_channel_on_discord_where_the_phrase_was_written() {
    let office = office();
    let discord = prepared_server(&office).await;
    {
        let mut server = discord.server();
        server.channels.extend([
            json!({ "id": "11", "name": "Voice Channels", "type": 4 }),
            json!({ "id": "12", "name": "General", "type": 2, "parent_id": "11" }),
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
    let bot = listen(&office, &discord).await;
    let known = discord.sent_in("shop").len();
    let known_elsewhere = discord.sent().len() - known;

    discord.write_in("shop", "Please clean up the Discord server now", json!({}));
    let sent = until_sent(&discord, "shop", known, 2).await;
    wait_for_more().await;
    bot.abort();

    assert_eq!(
        sent,
        [
            CLEANING.to_owned(),
            format!(
                "Deleted as empty: “General” and “Voice Channels”.\n\
                Moved into “archive” with all messages: “tasks”.\n\
                Deleted roles nobody in the office has: “Sam (Builder)”.\n\
                Renamed roles: “Sam (Builder)” to “Builder”.\n\
                Discord refused: “staff” (Discord answered 403 Forbidden: Missing Permissions).\n\
                {ARCHIVE_STAYS}"
            )
        ]
    );
    assert_eq!(discord.sent_in("shop").len(), known + 2, "the report comes once");
    assert_eq!(
        discord.sent().len() - discord.sent_in("shop").len(),
        known_elsewhere,
        "nothing of it is said anywhere else: {:?}",
        discord.sent()
    );
    let places = read_places(&office.state.work.tools.store, SERVER).unwrap();
    {
        let server = discord.server();
        assert!(!server.has_place("11") && !server.has_place("12"));
        assert_eq!(server.channel("tasks")["parent_id"], json!(places.archive.unwrap()));
        assert_eq!(
            server.channel("staff")["parent_id"],
            Value::Null,
            "the refused one stays"
        );
        assert!(server.roles.iter().all(|role| role["id"] != "30"));
        assert_eq!(server.roles[1]["name"], "Builder");
    }
    assert_eq!(
        discord.words_in("13"),
        [("the owner".to_owned(), "An old task.".to_owned())]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn reads_the_phrase_with_now_in_its_own_language_in_general_and_finds_nothing_to_clean() {
    let office = office();
    let discord = prepared_server(&office).await;
    let bot = listen(&office, &discord).await;
    let known = discord.sent_in("general").len();
    let known_in_shop = discord.sent_in("shop").len();
    let channels = discord.server().channels.clone();

    discord.write_in("general", "почисти сервер сейчас", json!({}));
    let in_russian = until_sent(&discord, "general", known, 2).await;
    discord.write_in("general", "indi discordu təmizlə", json!({}));
    let in_both = until_sent(&discord, "general", known, 4).await;
    bot.abort();

    assert_eq!(in_russian, [CLEANING, NOTHING_CHANGED]);
    assert_eq!(in_both, [CLEANING, NOTHING_CHANGED, CLEANING, NOTHING_CHANGED]);
    assert_eq!(discord.sent_in("shop").len(), known_in_shop);
    assert_eq!(
        discord.server().channels,
        channels,
        "the office's own places stay as they were"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn cleans_a_leftover_for_each_phrase_with_now_in_its_own_language_in_the_projects_channel() {
    let office = office();
    let discord = prepared_server(&office).await;
    let bot = listen(&office, &discord).await;
    let known = discord.sent_in("shop").len();
    let channels = discord.server().channels.clone();
    let phrases = [
        "почисти сервер сейчас",
        "Пожалуйста, очисти дискорд сейчас",
        "serveri təmizlə indi",
        "indi discordu təmizlə",
    ];

    let mut sent = Vec::new();
    for (index, phrase) in phrases.iter().enumerate() {
        let id = (50 + index).to_string();
        let name = format!("leftover-{index}");
        discord
            .server()
            .channels
            .push(json!({ "id": id, "name": name, "type": 0 }));
        discord.write_in("shop", phrase, json!({}));
        sent = until_sent(&discord, "shop", known, 2 * (index + 1)).await;
    }
    wait_for_more().await;
    bot.abort();

    let expected: Vec<String> = (0..phrases.len())
        .flat_map(|index| [CLEANING.to_owned(), format!("Deleted as empty: “leftover-{index}”.")])
        .collect();
    assert_eq!(
        sent, expected,
        "each phrase starts a clean of its own and gets its report"
    );
    assert_eq!(discord.sent_in("shop").len(), known + expected.len());
    assert_eq!(
        discord.server().channels,
        channels,
        "every leftover went, and nothing else"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn changes_nothing_on_the_server_for_what_only_looks_like_the_phrase() {
    let office = office();
    let discord = prepared_server(&office).await;
    discord.server().channels.extend([
        json!({ "id": "13", "name": "tasks", "type": 0 }),
        json!({ "id": "14", "name": "notes", "type": 0 }),
    ]);
    discord.write_in("tasks", "An old task.", json!({}));
    let bot = listen(&office, &discord).await;
    let known = discord.sent_in("shop").len();
    let channels = discord.server().channels.clone();
    let roles = discord.server().roles.clone();

    discord.write_in("shop", "don't clean the server", json!({}));
    until_sent(&discord, "shop", known, 1).await;
    discord.write_in("shop", "clean the kitchen", json!({}));
    until_sent(&discord, "shop", known, 2).await;
    discord.write_in("shop", "clean the server\nand the kitchen", json!({}));
    until_sent(&discord, "shop", known, 3).await;
    wait_for_more().await;
    bot.abort();

    assert_eq!(
        discord.sent_in("shop").split_off(known),
        [MODEL_ANSWER, MODEL_ANSWER, MODEL_ANSWER],
        "each goes to the coordinator like any other words"
    );
    assert_eq!(discord.server().channels, channels, "every channel stays where it was");
    assert_eq!(discord.server().roles, roles);
}

#[tokio::test(flavor = "multi_thread")]
async fn starts_no_second_clean_when_the_phrase_comes_again_before_the_first_is_done() {
    let office = office();
    let discord = prepared_server(&office).await;
    {
        let mut server = discord.server();
        server.channels.extend([
            json!({ "id": "13", "name": "tasks", "type": 0 }),
            json!({ "id": "14", "name": "notes", "type": 0 }),
        ]);
        server.slows_moves = true;
    }
    discord.write_in("tasks", "An old task.", json!({}));
    let bot = listen(&office, &discord).await;
    let known = discord.sent_in("shop").len();

    discord.write_in("shop", "clean the server", json!({}));
    until("the clean got as far as the move Discord slows down", || {
        discord.requests().iter().any(|request| request == "PATCH /channels/13")
    })
    .await;
    until_sent(&discord, "shop", known, 1).await;
    discord.write_in("shop", "CLEAN THE SERVER!", json!({}));
    let while_cleaning = until_sent(&discord, "shop", known, 2).await;
    discord.server().slows_moves = false;
    until_sent(&discord, "shop", known, 3).await;
    wait_for_more().await;
    bot.abort();

    assert_eq!(while_cleaning, [CLEANING, CLEANING]);
    assert_eq!(
        discord.sent_in("shop").split_off(known),
        [
            CLEANING.to_owned(),
            CLEANING.to_owned(),
            format!(
                "Deleted as empty: “notes”.\n\
                Moved into “archive” with all messages: “tasks”.\n\
                {ARCHIVE_STAYS}"
            )
        ],
        "one clean, told once"
    );
    let places = read_places(&office.state.work.tools.store, SERVER).unwrap();
    let server = discord.server();
    assert!(!server.has_place("14"));
    assert_eq!(server.channel("tasks")["parent_id"], json!(places.archive.unwrap()));
}

#[tokio::test(flavor = "multi_thread")]
async fn changes_nothing_more_when_the_phrase_comes_again_after_the_report() {
    let office = office();
    let discord = prepared_server(&office).await;
    discord.server().channels.extend([
        json!({ "id": "11", "name": "Voice Channels", "type": 4 }),
        json!({ "id": "12", "name": "General", "type": 2, "parent_id": "11" }),
        json!({ "id": "13", "name": "tasks", "type": 0 }),
    ]);
    discord.write_in("tasks", "An old task.", json!({}));
    let bot = listen(&office, &discord).await;
    let known = discord.sent_in("shop").len();

    discord.write_in("shop", "clean the server", json!({}));
    let first = until_sent(&discord, "shop", known, 2).await;
    let channels = discord.server().channels.clone();
    discord.write_in("shop", "clean the server", json!({}));
    let second = until_sent(&discord, "shop", known + 2, 2).await;
    wait_for_more().await;
    bot.abort();

    assert_eq!(
        first,
        [
            CLEANING.to_owned(),
            format!(
                "Deleted as empty: “General” and “Voice Channels”.\n\
                Moved into “archive” with all messages: “tasks”.\n\
                {ARCHIVE_STAYS}"
            )
        ]
    );
    assert_eq!(
        second,
        [CLEANING, NOTHING_CHANGED],
        "what is in “archive” already is neither moved nor told again"
    );
    assert_eq!(discord.sent_in("shop").len(), known + 4);
    assert_eq!(
        discord.server().channels,
        channels,
        "the second clean leaves all as the first did"
    );
    assert_eq!(
        discord.words_in("13"),
        [("the owner".to_owned(), "An old task.".to_owned())]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn keeps_what_the_owner_and_the_community_use_and_a_later_channel_until_the_phrase_comes_again() {
    let office = office();
    let discord = prepared_server(&office).await;
    let general = discord.channel_id("general");
    let shop = discord.channel_id("shop");
    {
        let mut server = discord.server();
        for channel in &mut server.channels {
            if channel["id"] == general.as_str() {
                channel["parent_id"] = json!("10");
            }
        }
        server.channels.extend([
            json!({ "id": "10", "name": "Text Channels", "type": 4 }),
            json!({ "id": "20", "name": "rules", "type": 0 }),
            json!({ "id": "21", "name": "moderators", "type": 0 }),
        ]);
        server
            .threads
            .push(json!({ "id": "40", "name": "A talk", "type": 11, "parent_id": shop }));
        server.rules_channel = Some("20".to_owned());
        server.updates_channel = Some("21".to_owned());
        server.roles.extend([
            colleagues_role("31", "Moderators", "0"),
            colleagues_role("32", "Sam (Builder)", "2048"),
        ]);
    }
    let bot = listen(&office, &discord).await;
    let known = discord.sent_in("general").len();
    let channels = discord.server().channels.clone();
    let roles = discord.server().roles.clone();

    discord.write_in("general", "clean the server", json!({}));
    let first = until_sent(&discord, "general", known, 2).await;
    let channels_after_first = discord.server().channels.clone();
    let roles_after_first = discord.server().roles.clone();
    discord
        .server()
        .channels
        .push(json!({ "id": "22", "name": "later", "type": 0, "parent_id": "10" }));
    wait_for_more().await;
    let is_left_without_the_phrase = discord.server().has_place("22");
    let said_without_the_phrase = discord.sent_in("general").len() - known - 2;
    discord.write_in("general", "Clean Discord", json!({}));
    let second = until_sent(&discord, "general", known + 2, 2).await;
    wait_for_more().await;
    bot.abort();

    assert_eq!(first, [CLEANING, NOTHING_CHANGED]);
    assert_eq!(
        channels_after_first, channels,
        "“Text Channels” around general, the rules and the updates channel stay, empty as they are"
    );
    assert_eq!(
        roles_after_first, roles,
        "a role of the owner's and one with rights stay"
    );
    assert!(
        is_left_without_the_phrase,
        "a channel added later stays until the owner asks"
    );
    assert_eq!(said_without_the_phrase, 0);
    assert_eq!(second, [CLEANING, "Deleted as empty: “later”."]);
    let server = discord.server();
    assert_eq!(server.channels, channels, "only the later channel went");
    assert_eq!(server.roles, roles);
    assert!(server.has_place("40"), "the thread in the project's channel stays");
}

#[tokio::test(flavor = "multi_thread")]
async fn lists_the_moves_discord_refuses_once_archive_holds_fifty_channels() {
    let office = office();
    let discord = prepared_server(&office).await;
    let archived: Vec<String> = (1..CATEGORY_LIMIT).map(|number| format!("kept-{number}")).collect();
    let left_over = ["old-1", "old-2", "old-3"];
    {
        let mut server = discord.server();
        server
            .channels
            .push(json!({ "id": "20", "name": "archive", "type": 4 }));
        for (index, name) in archived.iter().enumerate() {
            let id = (100 + index).to_string();
            server
                .channels
                .push(json!({ "id": id, "name": name, "type": 0, "parent_id": "20" }));
        }
        for (index, name) in left_over.iter().enumerate() {
            let id = (201 + index).to_string();
            server.channels.push(json!({ "id": id, "name": name, "type": 0 }));
        }
    }
    for name in archived.iter().map(String::as_str).chain(left_over) {
        discord.write_in(name, "Old words.", json!({}));
    }
    let limited = limit_categories(&discord).await;
    let bot = listen(&office, &limited).await;
    let known = discord.sent_in("general").len();

    discord.write_in("general", "clean the server", json!({}));
    let sent = until_sent(&discord, "general", known, 2).await;
    bot.abort();

    assert_eq!(
        sent,
        [
            CLEANING.to_owned(),
            format!(
                "Moved into “archive” with all messages: “old-1”.\n\
                Discord refused: “old-2” (Discord answered 400 Bad Request: {CATEGORY_IS_FULL}) \
                and “old-3” (Discord answered 400 Bad Request: {CATEGORY_IS_FULL}).\n\
                {ARCHIVE_STAYS}"
            )
        ]
    );
    assert_eq!(held_by(&discord, "20"), CATEGORY_LIMIT);
    {
        let server = discord.server();
        assert_eq!(server.channel("old-1")["parent_id"], "20");
        assert_eq!(server.channel("old-2")["parent_id"], Value::Null, "a refused one stays");
        assert_eq!(server.channel("old-3")["parent_id"], Value::Null, "a refused one stays");
    }
    for id in ["201", "202", "203"] {
        assert_eq!(
            discord.words_in(id),
            [("the owner".to_owned(), "Old words.".to_owned())]
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn cleans_on_the_phrase_from_the_offices_chat_and_tells_it_there_and_in_general() {
    let office = office();
    let discord = prepared_server(&office).await;
    discord.server().channels.extend(leftovers());
    discord.write_in("tasks", "An old task.", json!({}));
    let bot = listen(&office, &discord).await;
    let known = discord.sent_in("general").len();
    let known_elsewhere = discord.sent().len() - known;
    let known_in_chat = office.chat().len();

    office
        .state
        .work
        .receive(
            "written-in-the-page",
            &OwnerPlace::General,
            "Clean the server, please",
            &[],
        )
        .unwrap();
    let mirrored = until_sent(&discord, "general", known, 2).await;
    wait_for_more().await;
    bot.abort();

    let said: Vec<String> = office
        .chat()
        .split_off(known_in_chat)
        .into_iter()
        .filter(|(who, _)| who == COORDINATOR)
        .map(|(_, text)| text)
        .collect();
    assert_eq!(said, [CLEANING.to_owned(), leftovers_report()], "the chat gets both");
    assert_eq!(mirrored, said, "Discord's general shows what the chat shows");
    assert_eq!(discord.sent_in("general").len(), known + 2, "the report comes once");
    assert_eq!(
        discord.sent().len() - discord.sent_in("general").len(),
        known_elsewhere,
        "nothing of it is said anywhere else: {:?}",
        discord.sent()
    );
    let places = read_places(&office.state.work.tools.store, SERVER).unwrap();
    let server = discord.server();
    assert!(!server.has_place("14"));
    assert_eq!(server.channel("tasks")["parent_id"], json!(places.archive.unwrap()));
}

#[tokio::test(flavor = "multi_thread")]
async fn leaves_the_server_alone_when_somebody_other_than_the_owner_writes_the_phrase() {
    let office = office();
    let discord = prepared_server(&office).await;
    discord.server().channels.extend(leftovers());
    discord.write_in("tasks", "An old task.", json!({}));
    let bot = listen(&office, &discord).await;
    let known = discord.sent().len();
    let known_in_general = discord.sent_in("general").len();
    let known_in_chat = office.chat().len();
    let channels = discord.server().channels.clone();
    let roles = discord.server().roles.clone();

    let member = json!({ "author": { "id": "77", "username": "a member" } });
    let other_bot = json!({ "author": { "id": "78", "username": "another bot", "bot": true } });
    discord.write_in("general", "clean the server", member.clone());
    discord.write_in("shop", "Clean the server now, please", member);
    discord.write_in("general", "clean the server", other_bot);
    wait_for_more().await;
    let sent_to_others = discord.sent().split_off(known);
    let said_to_others = office.chat().split_off(known_in_chat);
    let channels_after_others = discord.server().channels.clone();
    let roles_after_others = discord.server().roles.clone();

    discord.write_in("general", "clean the server", json!({}));
    let sent_to_owner = until_sent(&discord, "general", known_in_general, 2).await;
    bot.abort();

    assert!(
        sent_to_others.is_empty(),
        "nobody but the owner gets an answer: {sent_to_others:?}"
    );
    assert!(
        said_to_others.is_empty(),
        "and the office's chat hears nothing of it: {said_to_others:?}"
    );
    assert_eq!(channels_after_others, channels, "every channel stays where it was");
    assert_eq!(roles_after_others, roles);
    assert_eq!(
        sent_to_owner,
        [CLEANING.to_owned(), leftovers_report()],
        "the same words from the owner do clean"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn reads_the_phrase_the_owner_writes_behind_the_bots_name_tag() {
    let office = office();
    let discord = prepared_server(&office).await;
    discord.server().channels.extend(leftovers());
    discord.write_in("tasks", "An old task.", json!({}));
    let bot = listen(&office, &discord).await;
    let known = discord.sent_in("general").len();

    let tagged = json!({ "mentions": [{ "id": BOT_ID, "bot": true }] });
    discord.write_in("general", &format!("<@{BOT_ID}> clean the server"), tagged);
    let sent = until_sent(&discord, "general", known, 2).await;
    wait_for_more().await;
    bot.abort();

    assert_eq!(sent, [CLEANING.to_owned(), leftovers_report()]);
    assert_eq!(discord.sent_in("general").len(), known + 2, "the report comes once");
}

#[tokio::test(flavor = "multi_thread")]
async fn deletes_an_empty_channel_of_every_kind_and_moves_a_forum_that_has_a_post() {
    let office = office();
    let discord = prepared_server(&office).await;
    let made_by_the_office = discord.server().channels.clone();
    {
        let mut server = discord.server();
        server.channels.extend([
            json!({ "id": "11", "name": "Community", "type": 4 }),
            json!({ "id": "12", "name": "lounge", "type": 2, "parent_id": "11" }),
            json!({ "id": "13", "name": "news", "type": 5, "parent_id": "11" }),
            json!({ "id": "14", "name": "town hall", "type": 13, "parent_id": "11" }),
            json!({ "id": "15", "name": "wishes", "type": 15, "parent_id": "11" }),
            json!({ "id": "16", "name": "questions", "type": 15, "parent_id": "11", "last_message_id": "41" }),
        ]);
        server
            .threads
            .push(json!({ "id": "41", "name": "How do I pay?", "type": 11, "parent_id": "16" }));
    }
    let bot = listen(&office, &discord).await;
    let known = discord.sent_in("general").len();

    discord.write_in("general", "clean the server", json!({}));
    let sent = until_sent(&discord, "general", known, 2).await;
    wait_for_more().await;
    bot.abort();

    assert_eq!(
        sent,
        [
            CLEANING.to_owned(),
            format!(
                "Deleted as empty: “lounge”, “news”, “town hall”, “wishes” and “Community”.\n\
                Moved into “archive” with all messages: “questions”.\n\
                {ARCHIVE_STAYS}"
            )
        ]
    );
    let places = read_places(&office.state.work.tools.store, SERVER).unwrap();
    let server = discord.server();
    for gone in ["11", "12", "13", "14", "15"] {
        assert!(!server.has_place(gone), "{gone} is empty and goes");
    }
    assert_eq!(server.channel("questions")["parent_id"], json!(places.archive.unwrap()));
    assert!(server.has_place("41"), "the forum's post stays");
    for kept in &made_by_the_office {
        assert!(server.channels.contains(kept), "the office's own stays: {kept}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn deletes_archive_once_the_owner_emptied_it_and_makes_it_again_when_it_is_needed() {
    let office = office();
    let discord = prepared_server(&office).await;
    discord.server().channels.extend(leftovers());
    discord.write_in("tasks", "An old task.", json!({}));
    let bot = listen(&office, &discord).await;
    let known = discord.sent_in("shop").len();

    discord.write_in("shop", "clean the server", json!({}));
    let first = until_sent(&discord, "shop", known, 2).await;
    let archives_after_first = archives(&discord).len();
    discord.server().channels.retain(|channel| channel["id"] != "13");
    discord.write_in("shop", "clean the server", json!({}));
    let second = until_sent(&discord, "shop", known + 2, 2).await;
    let archives_after_second = archives(&discord).len();
    discord
        .server()
        .channels
        .push(json!({ "id": "15", "name": "minutes", "type": 0 }));
    discord.write_in("minutes", "We met on Monday.", json!({}));
    discord.write_in("shop", "clean the server", json!({}));
    let third = until_sent(&discord, "shop", known + 4, 2).await;
    wait_for_more().await;
    bot.abort();

    assert_eq!(first, [CLEANING.to_owned(), leftovers_report()]);
    assert_eq!(archives_after_first, 1);
    assert_eq!(second, [CLEANING, "Deleted as empty: “archive”."]);
    assert_eq!(archives_after_second, 0, "an “archive” with nothing in it goes");
    assert_eq!(
        third,
        [
            CLEANING.to_owned(),
            format!("Moved into “archive” with all messages: “minutes”.\n{ARCHIVE_STAYS}")
        ]
    );
    let archives = archives(&discord);
    assert_eq!(archives.len(), 1, "a new “archive” holds what is moved later");
    assert_eq!(discord.server().channel("minutes")["parent_id"], archives[0]["id"]);
    assert_eq!(
        discord.words_in("15"),
        [("the owner".to_owned(), "We met on Monday.".to_owned())]
    );
}
