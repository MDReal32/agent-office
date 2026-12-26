mod support;

use std::sync::Arc;
use std::time::Duration;

use agent_office::settings::discord_settings::DiscordSettings;
use agent_office::work::discord::coordinator_bot::CoordinatorBot;
use agent_office::work::discord::manager_bot::ManagerBot;
use agent_office::work::ideas::idea::Idea;
use agent_office::work::ideas::idea_state::IdeaState;
use agent_office::work::talk::speaker::Speaker;
use futures_util::FutureExt;
use serde_json::{Value, json};
use tokio::task::JoinHandle;

use support::fake_discord::{BOT_TOKEN, FakeDiscord, MANAGER_TOKEN, OWNER};
use support::fake_server::SERVER;
use support::play_good_agent::play_good_agent;
use support::until::until;
use support::work_office::WorkOffice;

const UP: &str = "approve-idea";
const DOWN: &str = "reject-idea";
const CHOICE: [&str; 2] = ["Build it", "No"];
const TITLE: &str = "Gift cards";
const TEXT: &str = "People buy a card and send it to a friend.";
const BRAIN: &str = "agent-office/integration:.claude/office/project-brain.md";
const HOUR: i64 = 60 * 60;

/// An office whose coordinator answers every comment with a new version.
fn office() -> WorkOffice {
    WorkOffice::start(Arc::new(|turn| {
        async move {
            if turn.step() == "idea" {
                return Some(json!({ "text": "The card goes out as a link.", "is_new_version": true }));
            }

            play_good_agent(turn).await
        }
        .boxed()
    }))
}

fn connect(office: &WorkOffice, discord: &FakeDiscord) -> JoinHandle<()> {
    let settings = DiscordSettings {
        owner_id: OWNER.to_owned(),
        server_id: SERVER.to_owned(),
        coordinator_token: BOT_TOKEN.to_owned(),
        manager_token: MANAGER_TOKEN.to_owned(),
    };
    let manager = ManagerBot::new(reqwest::Client::new(), &discord.address, &settings);
    let coordinator = CoordinatorBot::new(reqwest::Client::new(), &discord.address, settings);
    let work = office.state.work.clone();
    work.tools.chat.join_discord();

    tokio::spawn(async move {
        tokio::join!(manager.run(&work), coordinator.run(&work));
    })
}

fn propose(office: &WorkOffice, title: &str, text: &str) -> i64 {
    let ideas = &office.state.work.tools.ideas;

    ideas.add("shop", Speaker::Coordinator, title, text).unwrap().id
}

fn idea(office: &WorkOffice, id: i64) -> Idea {
    office.state.work.tools.ideas.store.idea(id).unwrap().unwrap()
}

/// The idea's post, once both buttons are under it.
async fn post(office: &WorkOffice, id: i64) -> String {
    until("the idea can be decided on", || idea(office, id).words[0].has_buttons).await;

    idea(office, id).post_id.unwrap()
}

/// Wakes whoever shows the ideas, as time does.
async fn look_again(office: &WorkOffice) {
    office.state.work.tools.ideas.changed.notify_one();
    settle().await;
}

fn thread(discord: &FakeDiscord, id: &str) -> Value {
    let server = discord.server();

    server.threads.iter().find(|thread| thread["id"] == id).unwrap().clone()
}

fn tag(discord: &FakeDiscord, name: &str) -> Value {
    let server = discord.server();
    let tags = server.channel("ideas")["available_tags"].as_array().unwrap().clone();

    tags.into_iter().find(|tag| tag["name"] == name).unwrap()["id"].clone()
}

fn has_word(discord: &FakeDiscord, post: &str, text: &str) -> bool {
    discord.words_in(post).iter().any(|(_, said)| said.contains(text))
}

/// Long enough for everything that is on its way to arrive.
async fn settle() {
    tokio::time::sleep(Duration::from_millis(400)).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn posts_each_idea_once_without_a_sound() {
    let mut office = office();
    let discord = FakeDiscord::start().await;
    discord.lose_answers(true);
    let first = propose(&office, TITLE, TEXT);
    let bots = connect(&office, &discord);
    until("a post is made", || !discord.server().threads.is_empty()).await;
    settle().await;
    bots.abort();
    office.restart().await;
    discord.lose_answers(false);
    connect(&office, &discord);
    let id = post(&office, first).await;
    let ideas = &office.state.work.tools.ideas;
    let second = ideas
        .add("shop", Speaker::Reviewer, "Night look", "Dark colours after sunset.")
        .unwrap()
        .id;
    let other = post(&office, second).await;
    settle().await;

    assert_eq!(discord.server().threads.len(), 2, "one post per idea");
    let shown = thread(&discord, &id);
    assert_eq!(shown["name"], TITLE);
    assert_eq!(shown["parent_id"], discord.server().channel("ideas")["id"]);
    assert_eq!(discord.words_in(&id), [("Coordinator".to_owned(), TEXT.to_owned())]);
    assert_eq!(
        discord.words_in(&other)[0].1,
        "From the reviewer: Dark colours after sunset."
    );
    let message = &discord.messages_in(&id)[0];
    assert_eq!(message["flags"], 4100, "no sound and no previews");
    assert_eq!(message["allowed_mentions"], json!({ "parse": [] }));
    assert_eq!(discord.buttons(&id, false), CHOICE);
    assert!(discord.sent().is_empty(), "the owner gets no direct message");
}

#[tokio::test(flavor = "multi_thread")]
async fn builds_what_the_owner_likes_and_closes_the_post() {
    let office = office();
    let discord = FakeDiscord::start().await;
    connect(&office, &discord);
    let id = propose(&office, TITLE, TEXT);
    let post = post(&office, id).await;

    discord.press(&post, &post, UP, "43");
    until("a stranger is told", || discord.click_answers().len() == 1).await;
    assert_eq!(idea(&office, id).state, IdeaState::Open, "only the owner decides");
    assert_eq!(discord.click_answers()[0]["data"]["flags"], 64, "nobody else sees that");
    assert_eq!(discord.buttons(&post, false), CHOICE);

    discord.press(&post, &post, UP, OWNER);
    until("it is approved", || idea(&office, id).state == IdeaState::Approved).await;
    until("the buttons are gone", || discord.buttons(&post, false).is_empty()).await;
    discord.press(&post, &post, DOWN, OWNER);
    office.work_until(|office| idea(office, id).is_closed).await;

    let feature = office.feature(idea(&office, id).feature_id.unwrap());
    assert_eq!(feature.title, TITLE);
    assert_eq!(feature.request, format!("{TITLE}\n\n{TEXT}"));
    assert_eq!(office.state.work.tools.store.features().unwrap().len(), 1);
    assert!(has_word(&discord, &post, "On it, it's #1 now"));
    let shown = thread(&discord, &post);
    assert_eq!(shown["applied_tags"], json!([tag(&discord, "Approved")]));
    assert_eq!(discord.buttons(&post, true), ["Approved"], "the first press counts");
    assert!(discord.server().is_archived(&post));
    assert!(discord.sent().is_empty(), "the owner gets no direct message");
}

#[tokio::test(flavor = "multi_thread")]
async fn remembers_why_the_owner_turned_an_idea_down() {
    let office = office();
    let discord = FakeDiscord::start().await;
    connect(&office, &discord);
    let id = propose(&office, TITLE, TEXT);
    let post = post(&office, id).await;

    discord.press(&post, &post, DOWN, OWNER);
    until("it is closed", || idea(&office, id).is_closed).await;
    assert!(discord.server().is_archived(&post));
    assert_eq!(
        thread(&discord, &post)["applied_tags"],
        json!([tag(&discord, "Rejected")])
    );

    discord.server().open_thread(&post);
    discord.write_in_thread(&post, "Nobody here sends cards.", json!({}));
    until("the reason is taken", || idea(&office, id).reason.is_some()).await;
    office.work_until(|office| idea(office, id).is_closed).await;

    let brain = office.remote(&["show", BRAIN]);
    assert!(
        brain.contains("The owner turned down the idea “Gift cards”."),
        "{brain}"
    );
    assert!(brain.contains("Nobody here sends cards."), "{brain}");
    assert!(discord.server().is_archived(&post), "closed again");
    assert_eq!(discord.words_in(&post).len(), 2, "nothing is said to it");
}

#[tokio::test(flavor = "multi_thread")]
async fn designs_an_idea_anew_with_what_the_owner_says() {
    let office = office();
    let discord = FakeDiscord::start().await;
    connect(&office, &discord);
    let id = propose(&office, TITLE, TEXT);
    let post = post(&office, id).await;

    discord.write_in_thread(&post, "Not me", json!({ "author": { "id": "43" } }));
    discord.write_in_thread(&post, "By mail is slow.", json!({}));
    discord.write_in_thread(&post, "A link is better.", json!({}));
    until("both are heard", || idea(&office, id).words.len() == 3).await;
    office.work_until(|office| idea(office, id).words.len() == 4).await;
    until("the new version can be decided on", || {
        idea(&office, id).words[3].has_buttons
    })
    .await;

    let turns: Vec<_> = office.claude.turns();
    let answers: Vec<_> = turns.iter().filter(|turn| turn.step() == "idea").collect();
    assert_eq!(answers.len(), 1, "one answer to both");
    assert!(answers[0].prompt.contains("By mail is slow."));
    assert!(!answers[0].prompt.contains("Not me"));
    assert_eq!(discord.server().threads.len(), 1, "it stays in the same post");

    let version = idea(&office, id).words[3].message_id.clone().unwrap();
    assert_eq!(discord.buttons(&version, false), CHOICE);
    discord.press(&post, &version, UP, OWNER);
    until("it is approved", || idea(&office, id).state == IdeaState::Approved).await;
    office.work_until(|office| idea(office, id).is_closed).await;
    assert_eq!(
        office.feature(1).request,
        format!("{TITLE}\n\nThe card goes out as a link.")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn takes_the_buttons_away_when_the_owner_decides_in_the_chat() {
    let office = office();
    let discord = FakeDiscord::start().await;
    connect(&office, &discord);
    let id = propose(&office, TITLE, TEXT);
    let post = post(&office, id).await;
    discord.write_in_thread(&post, "By mail is slow.", json!({}));
    until("the comment is heard", || idea(&office, id).words.len() == 2).await;
    office.work_until(|office| idea(office, id).words.len() == 3).await;
    until("the new version can be decided on", || {
        idea(&office, id).words[2].has_buttons
    })
    .await;
    discord
        .server()
        .archive_thread(&post, "2015-01-01T00:00:00.000000+00:00");

    let ideas = &office.state.work.tools.ideas;
    assert!(ideas.decide(id, IdeaState::Approved, None, None).unwrap());
    office.work_until(|office| idea(office, id).is_closed).await;

    let version = idea(&office, id).words[2].message_id.clone().unwrap();
    assert_eq!(discord.buttons(&version, true), ["Approved"]);
    assert_eq!(discord.buttons(&version, false), Vec::<String>::new());
    assert_eq!(discord.buttons(&post, true), Vec::<String>::new());
    assert_eq!(discord.buttons(&post, false), Vec::<String>::new());
    assert!(discord.server().is_archived(&post));
}

#[tokio::test(flavor = "multi_thread")]
async fn keeps_open_ideas_open_unless_the_owner_puts_them_away() {
    let office = office();
    let discord = FakeDiscord::start().await;
    connect(&office, &discord);
    let resting = propose(&office, TITLE, TEXT);
    let closed = propose(&office, "Night look", "Dark colours after sunset.");
    let deleted = propose(&office, "Coupons", "Ten percent off for regulars.");
    let (one, two, three) = (
        post(&office, resting).await,
        post(&office, closed).await,
        post(&office, deleted).await,
    );
    settle().await;
    {
        let mut server = discord.server();
        server.archive_thread(&one, "2036-01-01T00:00:00.000000+00:00");
        server.archive_thread(&two, "2015-01-01T00:00:00.000000+00:00");
        server.threads.retain(|thread| thread["id"] != three.as_str());
    }
    look_again(&office).await;
    assert!(discord.server().is_archived(&one), "it doesn't look all the time");

    office.pass_time(HOUR);
    look_again(&office).await;

    assert!(!discord.server().is_archived(&one));
    assert!(discord.server().is_archived(&two));
    assert_eq!(idea(&office, deleted).state, IdeaState::Dropped);
    assert_eq!(discord.server().threads.len(), 2, "a deleted post stays deleted");
    assert!(discord.sent().is_empty(), "no pings");
}
