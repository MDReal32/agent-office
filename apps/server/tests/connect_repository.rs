mod support;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use agent_office::connect::connection::Connection;
use agent_office::connect::connection_state::ConnectionState;
use agent_office::connect::repository_connector_service::RepositoryConnectorService;
use agent_office::events::office_event::OfficeEvent;
use agent_office::multirepo::begin_journal::begin_journal;
use agent_office::multirepo::put_back_unfinished::put_back_unfinished;
use agent_office::work::steps::find_programs_in::find_programs_in;
use axum::http::{Method, StatusCode};
use futures_util::FutureExt;
use serde_json::{Value, json};
use tokio::sync::Semaphore;

use support::constants::API;
use support::folder_snapshot::{differences, folder_snapshot};
use support::play_good_agent::play_good_agent;
use support::roster_office::RosterOffice;
use support::scripted_claude::Script;
use support::scripted_turn::ScriptedTurn;
use support::until::until;
use support::work_office::{WorkOffice, create_repository, git};

const REPOSITORIES: [&str; 5] = ["shop", "blog", "blog-admin", "old", "theirs"];

const BLOG_OFFICE: &str = "coordinator: {agent: coordinator}
work:
  projects:
    blog:
      app: {start: open index.html, url: http://localhost:4000}
      release-without-alpha: true
";

/// Good agents beside a coordinator that connects what the owner names after "connect".
fn connecting() -> Script {
    Arc::new(|turn: ScriptedTurn| {
        async move {
            if !turn.is_for_the_coordinator() {
                return play_good_agent(turn).await;
            }
            let Some(name) = turn.prompt.split("connect ").nth(1) else {
                return Some(json!("Hi."));
            };
            let name = name.split_whitespace().next().unwrap();
            let arguments = json!({ "repository": name });

            Some(json!(
                turn.use_tool("office-home", "connect_repository", arguments).await
            ))
        }
        .boxed()
    })
}

/// A home that is a git repository with a shop, and a blog the owner has on GitHub.
fn home_beside_a_blog(script: Script) -> WorkOffice {
    let office = WorkOffice::start_home_of(&["shop"], script);
    let root = office.root().canonicalize().unwrap();
    create_repository(&root, "blog");
    office.github.show_repositories(&REPOSITORIES, &root);
    let home = root.join("home");
    git(&home, &["init", "--quiet", "-b", "main"]);
    git(&home, &["config", "user.name", "Owner"]);
    git(&home, &["config", "user.email", "owner@example.com"]);
    git(&home, &["add", "office.yml"]);
    git(&home, &["commit", "--quiet", "-m", "home"]);

    office
}

/// Has the blog's own repository say how its app is started.
fn describe_blog_app(office: &WorkOffice) {
    let blog = office.root().join("blog");
    std::fs::create_dir_all(blog.join(".claude/office")).unwrap();
    std::fs::write(blog.join(".claude/office/office.yml"), BLOG_OFFICE).unwrap();
    git(&blog, &["add", "--all"]);
    git(&blog, &["commit", "--quiet", "-m", "office"]);
    git(&blog, &["push", "--quiet", "origin", "HEAD:main"]);
}

fn home(office: &WorkOffice) -> PathBuf {
    office.root().canonicalize().unwrap().join("home")
}

fn connector(office: &WorkOffice) -> Arc<RepositoryConnectorService> {
    office.state.connector.clone().unwrap()
}

fn asked(office: &WorkOffice) -> Connection {
    connector(office).connection().unwrap()
}

/// What changed in the home, without folders that were only touched and git objects nothing names.
fn changes_since(before: &BTreeMap<String, String>, office: &WorkOffice) -> Vec<String> {
    differences(before, &folder_snapshot(&home(office)))
        .into_iter()
        .filter(|change| {
            let is_only_touched = [": ", ".git: ", "repos: "]
                .iter()
                .any(|folder| change.starts_with(folder));

            !is_only_touched && !change.starts_with(".git/objects")
        })
        .collect()
}

async fn say_yes(office: &WorkOffice) {
    let connector = connector(office);
    connector.accept(&asked(office).id).unwrap();
    until("the repository is settled", || {
        connector
            .connection()
            .is_none_or(|connection| connection.state != ConnectionState::Connecting)
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn connects_a_repository_from_the_chat_while_the_office_runs() {
    let office = home_beside_a_blog(connecting());
    let before = folder_snapshot(&home(&office));
    office.claude.set_usage(100.0, 100.0);

    let answer = office.say("connect blog").await;

    assert!(answer.starts_with("Found example-org/blog."), "{answer}");
    let waits = office.say("what do you think of it?").await;
    assert!(waits.contains("our Claude limit is used up"), "{waits}");
    let connection = asked(&office);
    assert_eq!(connection.state, ConnectionState::Asked);
    assert_eq!(
        (connection.github.as_str(), connection.name.as_str()),
        ("example-org/blog", "blog")
    );
    assert_eq!(
        differences(&before, &folder_snapshot(&home(&office))),
        Vec::<String>::new()
    );

    say_yes(&office).await;

    assert_eq!(connector(&office).connection(), None);
    let told = office.told().join("\n");
    assert!(told.contains("blog is in"), "{told}");
    assert!(told.contains("Nobody can test blog yet"), "{told}");
    let home = home(&office);
    let config = std::fs::read_to_string(home.join("office.yml")).unwrap();
    assert!(config.contains("github: example-org/blog"), "{config}");
    assert_eq!(git(&home, &["log", "-1", "--format=%s"]), "chore: connect blog");
    assert_eq!(
        git(&home, &["config", "--file", ".gitmodules", "submodule.blog.url"]),
        "https://github.com/example-org/blog.git"
    );
    let plan = office.state.floor_plan.current();
    let desks: Vec<_> = plan.occupants.iter().map(|desk| desk.id.as_str()).collect();
    for coordinator in ["coordinator", "shop-coordinator", "blog-coordinator"] {
        assert!(desks.contains(&coordinator), "{desks:?}");
    }
    assert_eq!(office.state.brief.places.current().len(), 2);
}

/// Nobody restarts the office or loads its page again for the people of a new repository to be there.
#[tokio::test(flavor = "multi_thread")]
async fn seats_the_new_repositorys_agents_on_every_open_page_at_once() {
    let office = home_beside_a_blog(connecting());
    let blog = office.root().join("blog");
    std::fs::create_dir_all(blog.join(".claude/agents")).unwrap();
    std::fs::write(
        blog.join(".claude/agents/editor.md"),
        "---\nname: editor\ndescription: Edits.\n---\n",
    )
    .unwrap();
    describe_blog_app(&office);
    office.say("connect blog").await;
    let mut page = office.state.events.subscribe().receiver;

    say_yes(&office).await;

    let shown = std::iter::from_fn(|| page.try_recv().ok())
        .filter_map(|event| match event {
            OfficeEvent::FloorPlanChanged { floor_plan } => Some(floor_plan),
            _ => None,
        })
        .last()
        .unwrap();
    let editor = shown.occupants.iter().find(|desk| desk.id == "blog:editor").unwrap();
    assert_eq!(editor.room_id, "blog:lobby");
    assert!(shown.rooms.iter().any(|room| room.id == editor.room_id));
}

#[tokio::test(flavor = "multi_thread")]
async fn makes_the_coordinator_the_master_in_the_same_conversation() {
    let office = home_beside_a_blog(connecting());
    office.say("connect blog").await;
    say_yes(&office).await;

    office.say("hello again").await;

    let turns = office.claude.turns();
    let talks: Vec<_> = turns.iter().filter(|turn| turn.is_for_the_coordinator()).collect();
    let [first, second] = talks.as_slice() else {
        panic!("{talks:?}");
    };
    assert!(first.folder.ends_with("home/repos/shop"));
    assert!(second.folder.ends_with("home"));
    assert_eq!(second.session_id, first.session_id);
    assert!(
        second
            .options
            .append_system_prompt
            .contains("You are the master coordinator")
    );
    assert!(
        second
            .options
            .allowed_tools
            .contains(&"mcp__work__ask_coordinator".to_owned())
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn works_in_the_new_repository_once_those_at_work_are_done() {
    let gate = Arc::new(Semaphore::new(0));
    let held = gate.clone();
    let office = home_beside_a_blog(Arc::new(move |turn: ScriptedTurn| {
        let held = held.clone();
        async move {
            if turn.is_for_the_coordinator() {
                return connecting()(turn).await;
            }
            held.acquire().await.unwrap().forget();
            play_good_agent(turn).await
        }
        .boxed()
    }));
    describe_blog_app(&office);
    let shop = office.ask_in("shop", "add a wish list");
    office.tick().await;
    assert_eq!(office.state.work.running_count(), 1);
    office.say("connect blog").await;
    say_yes(&office).await;
    let blog = office.ask_in("blog", "add a search");

    office.tick().await;
    office.tick().await;

    let running = |feature: i64| {
        office
            .tasks()
            .iter()
            .any(|task| task.feature_id == feature && office.state.work.running.lock().unwrap().contains_key(&task.id))
    };
    assert!(running(shop), "whoever was at work goes on");
    assert!(!running(blog), "their sandbox doesn't hide the new repository's work");
    assert!(
        !office.claude.steps().contains(&"prepare"),
        "nor is it prepared before they are done"
    );
    gate.add_permits(1000);
    office
        .work_until(|office| office.has_passed(shop) && office.has_passed(blog))
        .await;
    assert!(
        office.claude.steps().contains(&"prepare"),
        "{:?}",
        office.claude.steps()
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn puts_everything_back_when_a_step_fails_and_can_try_again() {
    let office = home_beside_a_blog(connecting());
    let before = folder_snapshot(&home(&office));
    office.say("connect blog").await;

    for step in ["clone", "submodule", "update-index"] {
        office.github.fail_git(Some(step));
        say_yes(&office).await;

        let ConnectionState::Failed { problem } = asked(&office).state else {
            panic!("{step} was to fail");
        };
        assert!(problem.contains("The office's log says why"), "{problem}");
        assert_eq!(changes_since(&before, &office), Vec::<String>::new(), "after {step}");
        assert_eq!(office.state.work.tools.projects().configs.len(), 1);
    }

    office.github.fail_git(None);
    say_yes(&office).await;
    assert_eq!(connector(&office).connection(), None);
    assert_eq!(office.state.work.tools.projects().configs.len(), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn calls_off_a_connection_whose_clone_hangs() {
    let silent = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let office = home_beside_a_blog(connecting());
    let before = folder_snapshot(&home(&office));
    office.say("connect blog").await;
    office
        .github
        .move_remotes(&format!("http://{}/", silent.local_addr().unwrap()));
    let connector = connector(&office);
    let id = asked(&office).id;
    connector.accept(&id).unwrap();
    let blog = home(&office).join("repos/blog");
    let (_held, _) = silent.accept().unwrap();
    assert!(!find_programs_in(&blog).await.is_empty());

    connector.turn_down(&id).unwrap();
    until("the connection is called off", || connector.connection().is_none()).await;

    assert!(!blog.exists());
    assert_eq!(changes_since(&before, &office), Vec::<String>::new());
    office
        .github
        .show_repositories(&REPOSITORIES, &office.root().canonicalize().unwrap());
    office.say("connect blog").await;
    say_yes(&office).await;
    assert_eq!(office.state.work.tools.projects().configs.len(), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn takes_back_a_connection_that_was_cut_short_before_the_next_start() {
    let office = home_beside_a_blog(connecting());
    let home = home(&office);
    let config = std::fs::read_to_string(home.join("office.yml")).unwrap();
    let mut journal = begin_journal(&home).unwrap();
    journal.back_up(&home.join("office.yml")).unwrap();
    journal.expect_tree(&home.join("repos/blog")).unwrap();
    std::fs::write(home.join("office.yml"), "half").unwrap();
    std::fs::create_dir(home.join("repos/blog")).unwrap();
    drop(journal);

    assert_eq!(put_back_unfinished(&home).unwrap(), Some(home.clone()));

    assert_eq!(std::fs::read_to_string(home.join("office.yml")).unwrap(), config);
    assert!(!home.join("repos/blog").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn asks_nothing_when_there_is_nothing_to_connect() {
    let office = home_beside_a_blog(connecting());

    for (name, reason) in [
        ("shop", "is connected already"),
        ("old", "is archived"),
        ("theirs", "may only read"),
        ("admin", "there is example-org/blog-admin"),
        ("nothing", "I see no repository"),
    ] {
        let answer = office.say(&format!("connect {name}")).await;

        assert!(answer.contains(reason), "{name}: {answer}");
        assert_eq!(connector(&office).connection(), None, "{name}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn is_no_command_in_an_office_of_one_repository() {
    let office = WorkOffice::start(connecting());
    office.say("hello").await;
    let coordinator = office.claude.turns().remove(0);
    assert!(!coordinator.options.mcp_servers.contains(&"office-home".to_owned()));
    let instructions = &coordinator.options.append_system_prompt;
    assert!(instructions.contains("belongs to it alone"), "{instructions}");
    office.claude.set_usage(100.0, 100.0);
    office.pass_time(3600);

    let answer = office.say("connect blog").await;

    assert!(answer.contains("our Claude limit is used up"), "{answer}");
}

#[tokio::test(flavor = "multi_thread")]
async fn changes_nothing_on_a_no() {
    let office = home_beside_a_blog(connecting());
    let before = folder_snapshot(&home(&office));
    office.say("connect https://github.com/example-org/blog").await;
    let id = asked(&office).id;

    connector(&office).turn_down(&id).unwrap();

    assert_eq!(connector(&office).connection(), None);
    assert_eq!(
        connector(&office).accept(&id).unwrap_err().status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        differences(&before, &folder_snapshot(&home(&office))),
        Vec::<String>::new()
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn lets_only_the_owner_have_a_repository_looked_up() {
    let office = home_beside_a_blog(connecting());

    office.say("hello").await;
    let turns = office.claude.turns();
    let coordinator = turns.iter().find(|turn| turn.is_for_the_coordinator()).unwrap();
    office.state.pm.turns.note_other();
    let answer = coordinator
        .use_tool("office-home", "connect_repository", json!({ "repository": "blog" }))
        .await;

    assert!(answer.contains("Only the owner connects"), "{answer}");
    assert_eq!(connector(&office).connection(), None);
}

#[tokio::test]
async fn shows_what_is_asked_to_the_superadmin_alone() {
    let office = RosterOffice::start().await;

    let (status, answer) = office.send(Method::GET, "/connection", None).await;
    assert_eq!((status, answer), (StatusCode::OK, json!({ "connection": Value::Null })));
    let (status, _) = office.send(Method::POST, "/connection/any/accept", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    for (method, path) in [
        (Method::GET, "/connection"),
        (Method::POST, "/connection/any/accept"),
        (Method::DELETE, "/connection/any"),
    ] {
        let refused = office
            .office
            .request(method, &format!("{API}{path}"), &office.member, None)
            .await;
        assert_eq!(refused.status, StatusCode::FORBIDDEN, "{path}");
    }
}
