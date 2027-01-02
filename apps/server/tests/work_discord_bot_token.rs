mod support;

use std::path::Path;
use std::sync::Arc;

use agent_office::settings::discord_settings::DiscordSettings;
use agent_office::work::chat::post_due_notes::post_due_notes;
use agent_office::work::discord::bot_token::forget_taken_bot::forget_taken_bot;
use agent_office::work::discord::start_discord::start_discord;
use futures_util::FutureExt;
use tokio::task::JoinHandle;

use support::fake_discord::{BOT_TOKEN, FakeDiscord, OWNER};
use support::fake_server::SERVER;
use support::play_good_agent::play_good_agent;
use support::scripted_claude::Script;
use support::until::until;
use support::work_office::WorkOffice;

const NOON_TO_MIDNIGHT: i64 = 12 * 60 * 60;

/// From midnight to ten in the morning, when the owner's quiet hours are over.
const MIDNIGHT_TO_MORNING: i64 = 10 * 60 * 60;

fn good_agents() -> Script {
    Arc::new(|turn| play_good_agent(turn).boxed())
}

fn settings(token: &str) -> DiscordSettings {
    DiscordSettings {
        owner_id: OWNER.to_owned(),
        server_id: SERVER.to_owned(),
        coordinator_token: token.to_owned(),
    }
}

/// Starts the office's bot as a starting office does, against the stand-in for Discord, with this home
/// folder.
fn start_bot(office: &WorkOffice, discord: &FakeDiscord, home: &Path, token: &str) -> JoinHandle<()> {
    let work = office.state.work.clone();
    work.tools.chat.join_discord(SERVER);
    forget_taken_bot(&work.tools).unwrap();
    let (settings, address, home) = (settings(token), discord.address.clone(), home.to_path_buf());

    tokio::spawn(async move { start_discord(work, Some(settings), &address, home).await })
}

async fn until_connected(discord: &FakeDiscord) {
    until("the bot connects", || !discord.introductions().is_empty()).await;
}

/// What the office's chat said about its bot.
fn bot_notes_in_chat(office: &WorkOffice) -> Vec<String> {
    let chat = office.chat().into_iter().map(|(_, text)| text);

    chat.filter(|text| text.contains("my Discord bot")).collect()
}

/// What the office still has to tell the owner about its bot.
fn bot_notes_waiting(office: &WorkOffice) -> Vec<String> {
    let notes = office.state.work.tools.store.notes().unwrap().into_iter();

    notes
        .map(|note| note.text)
        .filter(|text| text.contains("my Discord bot"))
        .collect()
}

/// The names of the files in the folder where the offices agree on their bots, and what they hold.
fn token_files(home: &Path) -> Vec<(String, String)> {
    let entries = std::fs::read_dir(home.join(".agent-office/discord")).unwrap();

    entries
        .map(|entry| {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();

            (name, std::fs::read_to_string(&path).unwrap())
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn keeps_a_second_office_off_the_bot_until_the_first_one_ended() {
    let home = tempfile::tempdir().unwrap();
    let first = WorkOffice::start_home(good_agents());
    let mut second = WorkOffice::start(good_agents());
    let (first_discord, second_discord) = (FakeDiscord::start().await, FakeDiscord::start().await);
    let first_bot = start_bot(&first, &first_discord, home.path(), BOT_TOKEN);
    until_connected(&first_discord).await;

    start_bot(&second, &second_discord, home.path(), BOT_TOKEN)
        .await
        .unwrap();
    post_due_notes(&second.state.work.tools).unwrap();

    assert!(second_discord.requests().is_empty(), "{:?}", second_discord.requests());
    assert!(second_discord.introductions().is_empty());
    assert!(!second.state.work.tools.chat.is_on_discord());
    let notes = bot_notes_in_chat(&second);
    assert_eq!(notes.len(), 1, "{:?}", second.chat());
    let first_folder = first.root().canonicalize().unwrap().join("home");
    for words in [
        "“Example Office”",
        &first_folder.display().to_string(),
        "stop that office",
        "`agent-office setup`",
        "start me again",
    ] {
        assert!(notes[0].contains(words), "{words} in {}", notes[0]);
    }

    let status = second.say("status").await;
    assert!(status.contains("shop: nothing to do"), "{status}");
    second.ask_for("Add a wish list");
    second.work_until(|office| office.has_passed(1)).await;
    post_due_notes(&second.state.work.tools).unwrap();
    assert_eq!(bot_notes_in_chat(&second).len(), 1, "it is said once");
    assert!(second_discord.requests().is_empty());

    for (name, content) in token_files(home.path()) {
        assert!(
            !name.contains(BOT_TOKEN) && !content.contains(BOT_TOKEN),
            "{name}: {content}"
        );
    }
    for (_, text) in first.chat().into_iter().chain(second.chat()) {
        assert!(!text.contains(BOT_TOKEN), "{text}");
    }

    first_bot.abort();
    assert!(first_bot.await.unwrap_err().is_cancelled());
    second.restart().await;
    let second_bot = start_bot(&second, &second_discord, home.path(), BOT_TOKEN);
    until_connected(&second_discord).await;
    second_bot.abort();
}

#[tokio::test(flavor = "multi_thread")]
async fn takes_back_a_note_that_waited_once_the_bot_is_free_again() {
    let home = tempfile::tempdir().unwrap();
    let first = WorkOffice::start_home(good_agents());
    let mut second = WorkOffice::start(good_agents());
    let (first_discord, second_discord) = (FakeDiscord::start().await, FakeDiscord::start().await);
    let first_bot = start_bot(&first, &first_discord, home.path(), BOT_TOKEN);
    until_connected(&first_discord).await;
    second.pass_time(NOON_TO_MIDNIGHT);

    start_bot(&second, &second_discord, home.path(), BOT_TOKEN)
        .await
        .unwrap();
    post_due_notes(&second.state.work.tools).unwrap();
    assert!(bot_notes_in_chat(&second).is_empty(), "it is night");
    assert_eq!(bot_notes_waiting(&second).len(), 1);

    first_bot.abort();
    assert!(first_bot.await.unwrap_err().is_cancelled());
    second.restart().await;
    let second_bot = start_bot(&second, &second_discord, home.path(), BOT_TOKEN);
    until_connected(&second_discord).await;
    second.pass_time(MIDNIGHT_TO_MORNING);
    post_due_notes(&second.state.work.tools).unwrap();

    assert!(bot_notes_waiting(&second).is_empty());
    assert!(bot_notes_in_chat(&second).is_empty(), "{:?}", second.chat());
    second_bot.abort();
}

/// The stand-in knows one token alone, so the second bot is refused there, but it does go to Discord.
#[tokio::test(flavor = "multi_thread")]
async fn never_keeps_an_office_off_a_bot_of_its_own() {
    let home = tempfile::tempdir().unwrap();
    let first = WorkOffice::start_home(good_agents());
    let second = WorkOffice::start(good_agents());
    let (first_discord, second_discord) = (FakeDiscord::start().await, FakeDiscord::start().await);
    let first_bot = start_bot(&first, &first_discord, home.path(), BOT_TOKEN);
    until_connected(&first_discord).await;

    let second_bot = start_bot(&second, &second_discord, home.path(), "another-bot-token");
    until("the second bot goes to Discord", || {
        !second_discord.requests().is_empty()
    })
    .await;

    post_due_notes(&second.state.work.tools).unwrap();
    assert!(bot_notes_in_chat(&second).is_empty(), "{:?}", second.chat());
    assert_eq!(token_files(home.path()).len(), 4, "a lock and its holder for each bot");
    first_bot.abort();
    second_bot.abort();
}
