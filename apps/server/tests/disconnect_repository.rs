mod support;

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use agent_office::connect::cannot_ask::CannotAsk;
use agent_office::connect::disconnection::Disconnection;
use agent_office::connect::disconnection_state::DisconnectionState;
use agent_office::connect::remove_repository::remove_repository;
use agent_office::connect::repository_disconnector_service::RepositoryDisconnectorService;
use agent_office::events::office_event::OfficeEvent;
use agent_office::floor_plan::floor_plan::FloorPlan;
use agent_office::multirepo::begin_journal::begin_journal;
use agent_office::multirepo::put_back_unfinished::put_back_unfinished;
use agent_office::office::send_message::SendMessage;
use agent_office::session::constants::ANSWER_PATIENCE;
use agent_office::work::messages::ask_coordinator::ask_coordinator;
use agent_office::work::tasks::feature_state::FeatureState;
use axum::http::{Method, StatusCode};
use futures_util::FutureExt;
use serde_json::{Value, json};
use tokio::sync::Semaphore;

use support::changes_since::changes_since;
use support::connecting::connecting;
use support::constants::API;
use support::describe_blog_app::describe_blog_app;
use support::folder_snapshot::{differences, folder_snapshot};
use support::home_beside_a_blog::home_beside_a_blog;
use support::play_good_agent::{finished, play_good_agent};
use support::roster_office::RosterOffice;
use support::scripted_claude::Script;
use support::scripted_turn::ScriptedTurn;
use support::until::until;
use support::work_office::{WorkOffice, git, try_git};

/// Longer than a repository takes to be on its way out when none of its agents is at work and nothing else
/// is waited for.
const A_MOMENT: Duration = Duration::from_millis(500);

fn disconnector(office: &WorkOffice) -> Arc<RepositoryDisconnectorService> {
    office.state.disconnector.clone().unwrap()
}

fn asked(office: &WorkOffice) -> Disconnection {
    disconnector(office).disconnection().unwrap()
}

/// Says yes to what the page asks, and waits until the repository is out or stays after all.
async fn say_yes(office: &WorkOffice) {
    let disconnector = disconnector(office);
    disconnector.accept(&asked(office).id).unwrap();
    until("the repository is out or stays", || {
        disconnector
            .disconnection()
            .is_none_or(|disconnection| !disconnection.state.is_under_way())
    })
    .await;
}

/// Connects the blog as the owner does, which makes it a submodule of the home.
async fn connect_blog(office: &WorkOffice) {
    describe_blog_app(office);
    office.say("connect blog").await;
    let connector = office.state.connector.clone().unwrap();
    connector.accept(&connector.connection().unwrap().id).unwrap();
    until("the blog is connected", || connector.connection().is_none()).await;
    office.told();
}

/// A home with a shop and a blog that was connected to it.
async fn home_of_two(script: Script) -> WorkOffice {
    let office = home_beside_a_blog(script);
    connect_blog(&office).await;

    office
}

/// A home whose only repository, the shop, was disconnected.
async fn home_of_none() -> WorkOffice {
    let office = home_beside_a_blog(connecting());
    disconnector(&office).ask("shop").unwrap();
    say_yes(&office).await;
    office.told();

    office
}

/// A home of none where "boss" is the owner and the coordinator listens in the chat.
async fn chat_home_of_none() -> WorkOffice {
    let office = home_of_none().await;
    office.state.superadmin.claim("boss").unwrap();
    office.state.pm.start();

    office
}

fn chat_message(text: &str) -> SendMessage {
    serde_json::from_value(json!({ "text": text })).unwrap()
}

/// Good agents beside a coordinator, where the blog is planned as two tasks that don't wait for each other,
/// its builders wait at `build`, and whoever saves there waits at `save`.
fn held_at(build: &Arc<Semaphore>, save: &Arc<Semaphore>) -> Script {
    let (build, save) = (build.clone(), save.clone());

    Arc::new(move |turn: ScriptedTurn| {
        let (build, save) = (build.clone(), save.clone());
        async move {
            if turn.is_for_the_coordinator() {
                return connecting()(turn).await;
            }
            if turn.is_in("blog") && turn.step() == "plan" {
                return finished(&plan_two_tasks());
            }
            if turn.is_in("blog") && turn.step() == "build" {
                build.acquire().await.unwrap().forget();
            }
            if turn.is_in("blog") && turn.step() == "save" {
                save.acquire().await.unwrap().forget();
            }
            play_good_agent(turn).await
        }
        .boxed()
    })
}

fn plan_two_tasks() -> Value {
    let tasks: Vec<Value> = ["Find a post", "Show what was found"]
        .iter()
        .map(|title| json!({ "title": title, "description": title, "acceptance": ["It works."], "depends_on": [] }))
        .collect();

    json!({
        "title": "Search",
        "plan_line": "Adds a search in two steps.",
        "feature_description": "Anyone can search the blog.",
        "tasks": tasks,
        "decisions": [],
        "red_flags": [],
    })
}

/// A home of two where both of the blog's builders are at work on a feature, which is answered with the
/// office.
async fn home_with_a_blog_at_work(build: &Arc<Semaphore>, save: &Arc<Semaphore>) -> (WorkOffice, i64) {
    let office = home_of_two(held_at(build, save)).await;
    let feature = office.ask_in("blog", "add a search");
    office.work_until(|office| count_blog_turns(office, "build") == 2).await;

    (office, feature)
}

/// How many times the blog's agents were given such a step so far.
fn count_blog_turns(office: &WorkOffice, step: &str) -> usize {
    office
        .claude
        .turns()
        .iter()
        .filter(|turn| turn.step() == step && turn.is_in("blog"))
        .count()
}

/// How many steps the blog's agents were given so far.
fn count_blog_steps(office: &WorkOffice) -> usize {
    office
        .claude
        .turns()
        .iter()
        .filter(|turn| turn.step() != "reply" && turn.is_in("blog"))
        .count()
}

/// The blog's desks and rooms on a floor plan.
fn find_blog_places(plan: &FloorPlan) -> Vec<&str> {
    let desks = plan.occupants.iter().map(|desk| desk.id.as_str());
    let rooms = plan.rooms.iter().map(|room| room.id.as_str());

    desks.chain(rooms).filter(|id| id.starts_with("blog")).collect()
}

fn count_projects(office: &WorkOffice) -> usize {
    office.state.work.tools.projects().configs.len()
}

/// How many times the coordinator who talks with the owner was asked so far.
fn count_coordinator_turns(office: &WorkOffice) -> usize {
    office
        .claude
        .turns()
        .iter()
        .filter(|turn| turn.is_for_the_coordinator())
        .count()
}

/// A coordinator whose answer ends only at `answer`, after it had what the owner names asked about.
fn answering_until(answer: &Arc<Semaphore>) -> Script {
    let answer = answer.clone();

    Arc::new(move |turn: ScriptedTurn| {
        let answer = answer.clone();
        async move {
            let is_answer = turn.is_for_the_coordinator();
            let said = connecting()(turn).await;
            if is_answer {
                answer.acquire().await.unwrap().forget();
            }

            said
        }
        .boxed()
    })
}

/// Says yes to what the page asks while the coordinator who had it asked still answers, and gives the home
/// as it was at that yes, a moment after it.
async fn say_yes_during_the_answer(office: &WorkOffice) -> BTreeMap<String, String> {
    let disconnector = disconnector(office);
    until("the page asks", || disconnector.disconnection().is_some()).await;
    let before = folder_snapshot(&office.home());
    disconnector.accept(&asked(office).id).unwrap();
    tokio::time::sleep(A_MOMENT).await;

    before
}

async fn let_pass(time: Duration) {
    tokio::time::pause();
    tokio::time::advance(time).await;
    tokio::time::resume();
}

#[tokio::test(flavor = "multi_thread")]
async fn takes_a_repository_out_while_the_office_runs() {
    let office = home_beside_a_blog(connecting());
    let home = office.home();
    let config = std::fs::read(home.join("office.yml")).unwrap();
    let blog = office.root().join("blog");
    std::fs::create_dir_all(blog.join(".claude/agents")).unwrap();
    std::fs::write(
        blog.join(".claude/agents/editor.md"),
        "---\nname: editor\ndescription: Edits.\n---\n",
    )
    .unwrap();
    connect_blog(&office).await;
    let feature = office.ask_in("blog", "add a search");
    let status = office.say("status").await;
    assert!(status.contains("blog"), "{status}");
    let find_submodule = || try_git(&home, &["config", "--file", ".gitmodules", "submodule.blog.url"]);
    assert!(find_submodule());
    assert_eq!(git(&home, &["ls-files", "repos/blog"]), "repos/blog");
    let before = folder_snapshot(&home);
    let kept = home.join(".state/disconnected/blog");
    let seated = office.state.floor_plan.current();
    for place in ["blog-coordinator", "blog:editor", "blog:lobby"] {
        assert!(find_blog_places(&seated).contains(&place), "{place}");
    }

    let request = disconnector(&office).ask("blog").unwrap();

    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        json!({
            "id": request.id,
            "name": "blog",
            "github": "example-org/blog",
            "address": "https://github.com/example-org/blog",
            "unfinishedFeatures": 1,
            "runningAgents": 0,
            "folder": kept.display().to_string(),
            "state": "asked",
        })
    );
    assert_eq!(differences(&before, &folder_snapshot(&home)), Vec::<String>::new());
    assert_eq!(count_projects(&office), 2);
    let mut page = office.state.events.subscribe().receiver;

    say_yes(&office).await;

    assert_eq!(disconnector(&office).disconnection(), None);
    let told = office.told().join("\n");
    assert!(
        told.starts_with(&format!(
            "blog is out of the office. Its folder is kept in {}.",
            kept.display()
        )),
        "{told}"
    );
    assert!(told.contains("delete it yourself"), "{told}");
    assert_eq!(std::fs::read(home.join("office.yml")).unwrap(), config);
    assert_eq!(git(&home, &["log", "-1", "--format=%s"]), "chore: disconnect blog");
    assert_eq!(git(&home, &["status", "--porcelain", "--untracked-files=no"]), "");
    assert!(!find_submodule());
    assert_eq!(git(&home, &["ls-files", "repos/blog"]), "");
    assert!(!home.join("repos/blog").exists());
    assert!(kept.join(".git").is_dir());
    assert_eq!(git(&kept, &["log", "-1", "--format=%s"]), "office");
    let events: Vec<OfficeEvent> = std::iter::from_fn(|| page.try_recv().ok()).collect();
    assert!(events.iter().any(|event| matches!(event, OfficeEvent::BriefChanged)));
    let shown = events
        .iter()
        .filter_map(|event| match event {
            OfficeEvent::FloorPlanChanged { floor_plan } => Some(floor_plan),
            _ => None,
        })
        .next_back()
        .unwrap();
    assert_eq!(find_blog_places(shown), Vec::<&str>::new());
    let briefs = office.state.brief.places.current();
    assert_eq!(
        briefs.iter().map(|place| place.name.as_str()).collect::<Vec<_>>(),
        ["shop"]
    );
    assert_eq!(count_projects(&office), 1);
    assert_eq!(office.feature(feature).state, FeatureState::Queued);
    let status = office.say("status").await;
    assert!(!status.contains("blog"), "{status}");
}

#[tokio::test(flavor = "multi_thread")]
async fn waits_until_the_repositorys_agents_have_saved_and_starts_nothing_new_there() {
    let (build, save) = (Arc::new(Semaphore::new(0)), Arc::new(Semaphore::new(0)));
    let (office, blog) = home_with_a_blog_at_work(&build, &save).await;
    let disconnector = disconnector(&office);
    let folder = office.home().join("repos/blog");

    let find_rows = || {
        let mut rows = office.tasks();
        rows.retain(|task| task.feature_id == blog);
        rows
    };
    let count = find_rows().len();
    assert!(count >= 2, "{count}");

    let request = disconnector.ask("blog").unwrap();
    assert_eq!((request.unfinished_features, request.running_agents), (1, 2));
    disconnector.accept(&request.id).unwrap();
    until("the blog's builders are told to save", || {
        count_blog_turns(&office, "save") == 2
    })
    .await;
    let steps = count_blog_steps(&office);
    save.add_permits(1);
    until("one of them has stopped", || asked(&office).running_agents == 1).await;
    let later = office.ask_in("blog", "add tags");
    let shop = office.ask_in("shop", "add a wish list");
    office.work_until(|office| office.has_passed(shop)).await;

    assert_eq!(count_blog_steps(&office), steps);
    assert_eq!(office.feature(later).state, FeatureState::Queued);
    let waiting = asked(&office);
    assert_eq!(
        (waiting.state, waiting.running_agents),
        (DisconnectionState::Stopping, 1)
    );
    assert!(folder.exists());
    assert_eq!(disconnector.ask("shop"), Err(CannotAsk::Busy));
    let connector = office.state.connector.clone().unwrap();
    assert_eq!(connector.ask("blog-admin").await, Err(CannotAsk::Busy));

    save.add_permits(1);
    until("the blog is out", || disconnector.disconnection().is_none()).await;

    assert!(!folder.exists());
    assert!(office.home().join(".state/disconnected/blog/e2e").exists());
    let rows = find_rows();
    assert_eq!(rows.len(), count);
    office.told();
    let more = office.ask_in("shop", "add a basket");
    office.work_until(|office| office.has_passed(more)).await;
    assert_eq!(count_blog_steps(&office), steps);
    assert!(office.feature(blog).state.is_unfinished());
    assert_eq!(office.feature(later).state, FeatureState::Queued);
    assert_eq!(find_rows(), rows);
    let told = office.told();
    assert!(!told.iter().any(|note| note.contains("blog")), "{told:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn leaves_everything_as_it_was_when_it_is_called_off_while_agents_save() {
    let (build, save) = (Arc::new(Semaphore::new(0)), Arc::new(Semaphore::new(0)));
    let (office, blog) = home_with_a_blog_at_work(&build, &save).await;
    let disconnector = disconnector(&office);
    let before = folder_snapshot(&office.home());
    let request = disconnector.ask("blog").unwrap();
    disconnector.accept(&request.id).unwrap();
    until("the blog's builders are told to save", || {
        count_blog_turns(&office, "save") == 2
    })
    .await;
    assert_eq!(asked(&office).state, DisconnectionState::Stopping);

    disconnector.turn_down(&request.id).unwrap();
    until("it is called off", || disconnector.disconnection().is_none()).await;

    assert_eq!(changes_since(&before, &office), Vec::<String>::new());
    assert_eq!(count_projects(&office), 2);
    let told = office.told().join("\n");
    assert!(!told.contains("is out of the office"), "{told}");
    build.add_permits(100);
    save.add_permits(100);
    office.work_until(|office| office.has_passed(blog)).await;
}

/// The coordinator of a home's only repository works in that repository's folder, where every program is
/// ended before the folder moves.
#[tokio::test(flavor = "multi_thread")]
async fn waits_for_the_coordinators_answer_before_it_takes_the_repository_out() {
    let answer = Arc::new(Semaphore::new(0));
    let office = home_beside_a_blog(answering_until(&answer));
    let disconnector = disconnector(&office);
    let yes = async {
        let before = say_yes_during_the_answer(&office).await;

        assert_eq!(asked(&office).state, DisconnectionState::Stopping);
        assert_eq!(changes_since(&before, &office), Vec::<String>::new());
        answer.add_permits(1);
    };

    let (said, ()) = tokio::join!(office.say("disconnect shop"), yes);
    until("the shop is out", || disconnector.disconnection().is_none()).await;

    assert!(!office.home().join("repos/shop").exists());
    assert!(office.home().join(".state/disconnected/shop/e2e").exists());
    assert_eq!(count_projects(&office), 0);
    let told = [said, office.told().join("\n")].join("\n");
    assert!(told.contains("shop is out of the office"), "{told}");
}

#[tokio::test(flavor = "multi_thread")]
async fn leaves_everything_as_it_was_when_it_is_called_off_while_the_coordinator_answers() {
    let answer = Arc::new(Semaphore::new(0));
    let office = home_beside_a_blog(answering_until(&answer));
    let disconnector = disconnector(&office);
    let no = async {
        let before = say_yes_during_the_answer(&office).await;
        let request = asked(&office);
        assert_eq!(request.state, DisconnectionState::Stopping);

        disconnector.turn_down(&request.id).unwrap();
        until("it is called off", || disconnector.disconnection().is_none()).await;
        answer.add_permits(1);

        before
    };

    let (said, before) = tokio::join!(office.say("disconnect shop"), no);

    assert_eq!(changes_since(&before, &office), Vec::<String>::new());
    assert_eq!(count_projects(&office), 1);
    let told = [said, office.told().join("\n")].join("\n");
    assert!(!told.contains("is out of the office"), "{told}");
}

/// On one thread, which is what lets a test move the office's clock on.
#[tokio::test]
async fn takes_the_repository_out_when_the_coordinators_answer_takes_too_long() {
    let answer = Arc::new(Semaphore::new(0));
    let office = home_beside_a_blog(answering_until(&answer));
    let disconnector = disconnector(&office);
    let yes = async {
        say_yes_during_the_answer(&office).await;
        assert_eq!(asked(&office).state, DisconnectionState::Stopping);

        let_pass(ANSWER_PATIENCE).await;
        until("the shop is out", || disconnector.disconnection().is_none()).await;

        assert!(office.home().join(".state/disconnected/shop/e2e").exists());
        assert_eq!(count_projects(&office), 0);
        answer.add_permits(1);
    };

    tokio::join!(office.say("disconnect shop"), yes);
}

#[tokio::test(flavor = "multi_thread")]
async fn has_the_coordinator_of_the_one_repository_left_talk_on_in_the_same_conversation() {
    let office = home_of_two(connecting()).await;
    office.say("hello").await;
    disconnector(&office).ask("blog").unwrap();
    say_yes(&office).await;

    office.say("hello again").await;

    let turns = office.claude.turns();
    let talks: Vec<_> = turns.iter().filter(|turn| turn.is_for_the_coordinator()).collect();
    let [.., master, alone] = talks.as_slice() else {
        panic!("{talks:?}");
    };
    assert!(master.folder.ends_with("home"));
    assert!(alone.folder.ends_with("home/repos/shop"));
    assert_eq!(alone.session_id, master.session_id);
    assert!(
        !alone
            .options
            .append_system_prompt
            .contains("You are the master coordinator")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn has_the_homes_coordinator_talk_on_once_the_last_repository_is_out() {
    let office = home_beside_a_blog(connecting());
    office.say("hello").await;
    disconnector(&office).ask("shop").unwrap();
    say_yes(&office).await;

    office.say("hello again").await;

    assert_eq!(disconnector(&office).disconnection(), None);
    let turns = office.claude.turns();
    let talks: Vec<_> = turns.iter().filter(|turn| turn.is_for_the_coordinator()).collect();
    let [first, second] = talks.as_slice() else {
        panic!("{talks:?}");
    };
    assert!(first.folder.ends_with("home/repos/shop"));
    assert!(second.folder.ends_with("home"));
    assert_eq!(second.session_id, first.session_id);
    assert_eq!(count_projects(&office), 0);
    assert!(office.home().join(".state/disconnected/shop/e2e").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_the_owners_disconnect_in_the_chat_once_the_last_repository_is_out() {
    let office = chat_home_of_none().await;
    let state = &office.state;

    state
        .chat
        .send("founder-boss", &chat_message("disconnect shop"))
        .unwrap();
    ask_coordinator(&state.work, &state.pm).await.unwrap();

    assert_eq!(
        office.told(),
        ["No repository called “shop” is connected to this office. No repository here can be disconnected."]
    );
    assert_eq!(disconnector(&office).disconnection(), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn connects_from_the_chat_once_the_last_repository_is_out_whatever_the_limit() {
    let office = chat_home_of_none().await;
    let state = &office.state;
    office.claude.set_usage(100.0, 100.0);
    office.pass_time(3600);

    state.chat.send("founder-boss", &chat_message("connect blog")).unwrap();
    ask_coordinator(&state.work, &state.pm).await.unwrap();

    let told = office.told().join("\n");
    assert!(told.contains("Found example-org/blog."), "{told}");
    assert_eq!(state.connector.clone().unwrap().connection().unwrap().name, "blog");
}

#[tokio::test(flavor = "multi_thread")]
async fn lets_only_the_owner_disconnect_in_the_chat_once_the_last_repository_is_out() {
    let office = chat_home_of_none().await;
    let state = &office.state;
    let before = office.chat().len();

    state
        .chat
        .send("founder-guest", &chat_message("disconnect shop"))
        .unwrap();
    until("the guest is answered", || office.chat().len() == before + 2).await;

    let chat = office.chat();
    assert!(chat[before + 1].1.starts_with("Only the owner disconnects"), "{chat:?}");
    assert_eq!(disconnector(&office).disconnection(), None);
    assert!(state.work.tools.store.incoming().unwrap().is_empty());
}

/// Nothing but the office's start is between the last repository going out and the next coming in.
#[tokio::test(flavor = "multi_thread")]
async fn connects_and_works_in_a_repository_when_it_starts_with_none() {
    let mut office = home_of_none().await;
    office.restart().await;
    assert_eq!(count_projects(&office), 0);
    assert_eq!(disconnector(&office).disconnection(), None);
    let connector = office.state.connector.clone().unwrap();
    describe_blog_app(&office);

    let answer = office.say("connect blog").await;

    assert!(answer.starts_with("Found example-org/blog."), "{answer}");
    connector.accept(&connector.connection().unwrap().id).unwrap();
    until("the blog is connected", || connector.connection().is_none()).await;
    let told = office.told().join("\n");
    assert!(told.contains("blog is in"), "{told}");
    assert_eq!(count_projects(&office), 1);
    let blog = office.ask_in("blog", "add a search");
    office.work_until(|office| office.has_passed(blog)).await;
}

/// Each try that failed left nothing behind, so the one that works keeps the folder under its own name and
/// tells the owner so.
#[tokio::test(flavor = "multi_thread")]
async fn puts_everything_back_when_a_step_fails_and_can_try_again() {
    let office = home_of_two(connecting()).await;
    let home = office.home();
    let before = folder_snapshot(&home);
    disconnector(&office).ask("blog").unwrap();

    for step in ["list", "rm", "--remove-section"] {
        office.github.fail_git(Some(step));
        say_yes(&office).await;

        let DisconnectionState::Failed { problem } = asked(&office).state else {
            panic!("{step} was to fail");
        };
        assert!(problem.contains("git couldn't take it out"), "{problem}");
        assert_eq!(changes_since(&before, &office), Vec::<String>::new(), "after {step}");
        assert_eq!(count_projects(&office), 2, "after {step}");
        assert_eq!(office.told(), Vec::<String>::new(), "after {step}");
    }

    office.github.fail_git(None);
    say_yes(&office).await;
    assert_eq!(disconnector(&office).disconnection(), None);
    assert_eq!(count_projects(&office), 1);
    let kept = home.join(".state/disconnected/blog");
    let told = office.told().join("\n");
    assert!(
        told.contains(&format!("Its folder is kept in {}.", kept.display())),
        "{told}"
    );
    assert!(kept.join("e2e").exists());
    assert!(!home.join("repos/blog").exists());
}

/// The rooms and agents are read once before the steps are kept and once more to show them, and the home's
/// commit lies between the two. An agent file that is spoiled right then makes only the second reading fail.
#[tokio::test(flavor = "multi_thread")]
async fn stays_done_when_the_office_cannot_be_shown_without_it_afterwards() {
    let office = home_beside_a_blog(connecting());
    let home = office.home();
    let without_blog = std::fs::read(home.join("office.yml")).unwrap();
    connect_blog(&office).await;
    let kept = home.join(".state/disconnected/blog");
    let agents = home.join(".claude/agents");
    std::fs::create_dir_all(&agents).unwrap();
    let spoiled = agents.join("spoiled.md");
    let spoil = {
        let spoiled = spoiled.clone();
        move || std::fs::write(&spoiled, "---\ndepartment: ''\n---\n").unwrap()
    };
    disconnector(&office).ask("blog").unwrap();
    office.github.before_git("commit", spoil);

    say_yes(&office).await;

    assert_eq!(disconnector(&office).disconnection(), None);
    let told = office.told().join("\n");
    assert!(
        told.contains(&format!("Its folder is kept in {}.", kept.display())),
        "{told}"
    );
    assert_eq!(std::fs::read(home.join("office.yml")).unwrap(), without_blog);
    assert!(kept.join(".git").is_dir());
    assert_eq!(count_projects(&office), 1);
    let loader = &office.state.hiring.floor_plan_loader;
    assert!(loader.check().is_err());
    assert!(find_blog_places(&office.state.floor_plan.current()).contains(&"blog-coordinator"));

    std::fs::remove_file(spoiled).unwrap();
    loader.follow().unwrap();

    assert_eq!(find_blog_places(&office.state.floor_plan.current()), Vec::<&str>::new());
}

#[tokio::test(flavor = "multi_thread")]
async fn puts_back_a_disconnect_that_was_cut_short_before_the_next_start() {
    let mut office = home_of_two(connecting()).await;
    let home = office.home();
    let before = folder_snapshot(&home);
    let mut journal = begin_journal(&home).unwrap();
    let kept = remove_repository(&office.github.runner(), &home, "blog", &mut journal)
        .await
        .unwrap();
    assert!(kept.join("e2e").exists());
    assert!(!home.join("repos/blog").exists());
    drop(journal);

    assert_eq!(put_back_unfinished(&home).unwrap(), Some(home.clone()));
    office.restart().await;

    assert_eq!(changes_since(&before, &office), Vec::<String>::new());
    assert_eq!(count_projects(&office), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn asks_nothing_about_a_repository_that_is_not_connected() {
    let office = home_of_two(connecting()).await;

    let refusal = disconnector(&office).ask("news").unwrap_err();

    assert_eq!(
        refusal,
        CannotAsk::NotConnected {
            name: "news".to_owned(),
            connected: vec!["shop".to_owned(), "blog".to_owned()],
        }
    );
    assert_eq!(
        refusal.to_string(),
        "No repository called “news” is connected to this office. Connected are: shop, blog."
    );
    assert_eq!(disconnector(&office).disconnection(), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn asks_nothing_about_the_repository_the_home_was_made_from() {
    let office = WorkOffice::start_home_made_from_a_shop(connecting());
    let disconnector = disconnector(&office);

    for name in ["shop", "Shop"] {
        assert_eq!(
            disconnector.ask(name),
            Err(CannotAsk::Main("shop".to_owned())),
            "{name}"
        );
    }
    assert_eq!(
        disconnector.ask("blog"),
        Err(CannotAsk::NotConnected {
            name: "blog".to_owned(),
            connected: Vec::new(),
        })
    );
    assert_eq!(disconnector.disconnection(), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn asks_about_one_repository_at_a_time() {
    let office = home_beside_a_blog(connecting());
    let disconnector = disconnector(&office);
    let connector = office.state.connector.clone().unwrap();
    office.say("connect blog").await;
    let connection = connector.connection().unwrap();

    assert_eq!(disconnector.ask("shop"), Err(CannotAsk::Unanswered("blog".to_owned())));
    assert_eq!(disconnector.disconnection(), None);

    connector.turn_down(&connection.id).unwrap();
    disconnector.ask("shop").unwrap();

    assert_eq!(
        connector.ask("blog").await,
        Err(CannotAsk::Unanswered("shop".to_owned()))
    );
    assert_eq!(connector.connection(), None);
    assert_eq!(disconnector.ask("shop"), Err(CannotAsk::Unanswered("shop".to_owned())));
}

#[tokio::test(flavor = "multi_thread")]
async fn is_not_there_in_an_office_of_one_repository() {
    let office = WorkOffice::start(connecting());

    assert!(office.state.disconnector.is_none());
    assert!(office.state.connector.is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn asks_about_a_repository_from_the_chat_before_anything_that_waits() {
    let office = home_of_two(connecting()).await;
    let before = folder_snapshot(&office.home());
    office.claude.set_usage(100.0, 100.0);
    office.pass_time(3600);
    let waits = office.say("what do you think of the blog?").await;
    assert!(waits.contains("our Claude limit is used up"), "{waits}");

    let answer = office.say("disconnect blog").await;

    assert!(
        answer.starts_with("A window on the office page now asks the owner whether blog really leaves this office."),
        "{answer}"
    );
    let request = asked(&office);
    assert_eq!(
        (request.name.as_str(), request.state),
        ("blog", DisconnectionState::Asked)
    );
    assert_eq!(
        differences(&before, &folder_snapshot(&office.home())),
        Vec::<String>::new()
    );
    assert_eq!(count_projects(&office), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn hears_the_command_in_the_owners_other_languages() {
    let office = home_of_two(connecting()).await;
    office.claude.set_usage(100.0, 100.0);
    office.pass_time(3600);

    for text in [
        "отключи blog",
        "убери blog из офиса",
        "blog-u ofisdən ayır",
        "blog-u çıxar",
    ] {
        let talks = count_coordinator_turns(&office);

        let answer = office.say(text).await;

        assert_eq!(answer, "Hi.", "{text}");
        assert_eq!(count_coordinator_turns(&office), talks + 1, "{text}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn takes_a_message_that_names_a_project_too_or_no_repository_as_any_other() {
    let office = home_of_two(connecting()).await;
    office.claude.set_usage(100.0, 100.0);
    office.pass_time(3600);
    let talks = count_coordinator_turns(&office);

    for text in [
        "disconnect",
        "shop disconnect blog",
        "disconnect shop blog",
        "remove blog",
    ] {
        let waits = office.say(text).await;

        assert!(waits.contains("our Claude limit is used up"), "{text}: {waits}");
    }
    let queued = office.say("shop: disconnect blog").await;

    assert!(queued.starts_with("On it. “disconnect blog” is #"), "{queued}");
    assert_eq!(count_coordinator_turns(&office), talks);
    assert_eq!(disconnector(&office).disconnection(), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn says_in_the_chat_why_it_asks_nothing() {
    let office = home_of_two(connecting()).await;

    let unknown = office.say("disconnect news").await;

    assert!(
        unknown.contains("No repository called “news” is connected to this office. Connected are: shop, blog."),
        "{unknown}"
    );
    assert_eq!(disconnector(&office).disconnection(), None);

    office.say("disconnect blog").await;
    let second = office.say("disconnect shop").await;

    assert!(second.contains("The office page still asks about blog."), "{second}");
    assert_eq!(asked(&office).name, "blog");
}

#[tokio::test(flavor = "multi_thread")]
async fn says_in_the_chat_that_the_repository_the_home_was_made_from_stays() {
    let office = WorkOffice::start_home_made_from_a_shop(connecting());

    let answer = office.say("disconnect shop").await;

    assert!(
        answer.contains("shop is the repository this office was made from, so it can't be disconnected."),
        "{answer}"
    );
    assert_eq!(disconnector(&office).disconnection(), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn is_no_command_in_an_office_of_one_repository() {
    let office = WorkOffice::start(connecting());
    office.say("hello").await;
    let coordinator = office.claude.turns().remove(0);
    assert!(!coordinator.options.mcp_servers.contains(&"office-home".to_owned()));
    let instructions = &coordinator.options.append_system_prompt;
    assert!(instructions.contains("can't be disconnected from it"), "{instructions}");
    office.claude.set_usage(100.0, 100.0);
    office.pass_time(3600);

    let answer = office.say("disconnect shop").await;

    assert!(answer.contains("our Claude limit is used up"), "{answer}");
}

#[tokio::test(flavor = "multi_thread")]
async fn lets_only_the_owner_have_a_repository_asked_about() {
    let office = home_of_two(connecting()).await;
    let turns = office.claude.turns();
    let coordinator = turns.iter().find(|turn| turn.is_for_the_coordinator()).unwrap();
    office.state.pm.turns.note_other();

    let answer = coordinator
        .use_tool("office-home", "disconnect_repository", json!({ "repository": "blog" }))
        .await;

    assert!(answer.contains("Only the owner disconnects"), "{answer}");
    assert_eq!(disconnector(&office).disconnection(), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn changes_nothing_on_a_no() {
    let office = home_of_two(connecting()).await;
    let before = folder_snapshot(&office.home());
    let disconnector = disconnector(&office);
    let request = disconnector.ask("blog").unwrap();

    disconnector.turn_down(&request.id).unwrap();

    assert_eq!(disconnector.disconnection(), None);
    assert_eq!(
        disconnector.accept(&request.id).unwrap_err().status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        differences(&before, &folder_snapshot(&office.home())),
        Vec::<String>::new()
    );
    assert_eq!(count_projects(&office), 2);
    assert_eq!(office.told(), Vec::<String>::new());
}

#[tokio::test]
async fn shows_what_is_asked_to_the_superadmin_alone() {
    let office = RosterOffice::start().await;

    let (status, answer) = office.send(Method::GET, "/disconnection", None).await;
    assert_eq!(
        (status, answer),
        (StatusCode::OK, json!({ "disconnection": Value::Null }))
    );
    for (method, path) in [
        (Method::POST, "/disconnection/any/accept"),
        (Method::DELETE, "/disconnection/any"),
    ] {
        let (status, _) = office.send(method, path, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
    }

    for (method, path) in [
        (Method::GET, "/disconnection"),
        (Method::POST, "/disconnection/any/accept"),
        (Method::DELETE, "/disconnection/any"),
    ] {
        let refused = office
            .office
            .request(method, &format!("{API}{path}"), &office.member, None)
            .await;
        assert_eq!(refused.status, StatusCode::FORBIDDEN, "{path}");
    }
}
