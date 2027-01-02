mod support;

use agent_office::database::open_office_database::open_office_database;
use agent_office::desk::desk_details::DeskDetails;
use agent_office::desk::read_desk_details::read_desk_details;
use agent_office::events::office_event::OfficeEvent;
use agent_office::floor_plan::occupant::Occupant;
use agent_office::office::send_message::SendMessage;
use agent_office::work::owner::owner_place::OwnerPlace;
use agent_office::work::tasks::feature::Feature;
use agent_office::work::tasks::feature_state::FeatureState;
use serde_json::{Value, json};
use support::fake_github::FakeGithub;
use support::test_office::TestOffice;
use support::until::until;

const MASTER: &str = "---\nname: coordinator\ndescription: Talks with the owner.\nperson: {name: Aysel, gender: female, look: {skin: '#d8a47f', hair: bun, hairColor: '#3b2416', top: '#7c3aed', bottom: '#1f2937', glasses: false, beard: false}}\n---\nYou lead.\n";

const OWNER_DESK: &str = "founder-octocat";

struct Home {
    office: TestOffice,
    folder: tempfile::TempDir,
    _github: FakeGithub,
}

/// A home whose master is described and whose repositories describe no coordinator of their own.
async fn home_of(repositories: &[&str]) -> Home {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path();
    let listed: String = repositories
        .iter()
        .map(|name| format!("  {name}: {{github: example-org/{name}}}\n"))
        .collect();
    let config = format!(
        "office: {{name: Example Office, owner: octocat}}\ncoordinator: {{agent: coordinator}}\nrepos:\n{listed}"
    );
    std::fs::write(root.join("office.yml"), config).unwrap();
    std::fs::create_dir_all(root.join(".claude/agents")).unwrap();
    std::fs::write(root.join(".claude/agents/coordinator.md"), MASTER).unwrap();
    for name in repositories {
        let office = root.join("repos").join(name).join(".claude/office");
        std::fs::create_dir_all(&office).unwrap();
        std::fs::write(office.join("office.yml"), "coordinator: {agent: coordinator}\n").unwrap();
    }
    let github = FakeGithub::start().await;
    let database = open_office_database(&root.join("agent-office.db")).unwrap();

    Home {
        office: TestOffice::start_in_home(root, database, github.endpoints()),
        folder,
        _github: github,
    }
}

fn write_in_repository(home: &Home, repository: &str, file: &str, text: &str) {
    let path = home
        .folder
        .path()
        .join("repos")
        .join(repository)
        .join(".claude")
        .join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// Two repositories that each have a reviewer, the shop's in a room of its own.
async fn home_with_reviewers() -> Home {
    let home = home_of(&["shop", "blog"]).await;
    let rooms = "coordinator: {agent: lead}\nrooms: {quality: [qa]}\n";
    write_in_repository(&home, "shop", "office/office.yml", rooms);
    let reviewer = "---\nname: reviewer\ndescription: Reviews.\ndepartment: qa\nbackup-model: haiku\n---\nReview.\n";
    write_in_repository(&home, "shop", "agents/reviewer.md", reviewer);
    write_in_repository(
        &home,
        "shop",
        "agents/lead.md",
        "---\nname: lead\ndescription: Leads.\n---\n",
    );
    write_in_repository(&home, "shop", "agents/broken.md", "---\nname: [\n---\n");
    write_in_repository(&home, "blog", "agents/reviewer.md", reviewer);
    home.office.state.hiring.floor_plan_loader.follow().unwrap();

    home
}

fn describe(occupant: &Occupant) -> (String, Option<String>, Option<String>, bool) {
    let coordination = occupant.coordination.clone().unwrap();

    (
        occupant.id.clone(),
        occupant.person.as_ref().map(|person| person.name.clone()),
        coordination.repository,
        coordination.is_master,
    )
}

fn message(text: &str, conversation_id: &str) -> SendMessage {
    SendMessage {
        text: text.to_owned(),
        images: Vec::new(),
        conversation_id: Some(conversation_id.to_owned()),
    }
}

#[tokio::test]
async fn has_the_homes_coordinator_do_both_jobs_while_there_is_one_repository() {
    let home = home_of(&["shop"]).await;

    let plan = home.office.state.floor_plan.current();

    let seated: Vec<_> = plan.occupants.iter().map(describe).collect();
    assert_eq!(
        seated,
        [(
            "coordinator".to_owned(),
            Some("Aysel".to_owned()),
            Some("shop".to_owned()),
            false
        )]
    );
}

#[tokio::test]
async fn lets_who_talks_with_the_owner_read_the_home_but_not_its_secrets() {
    for repositories in [&["shop"][..], &["shop", "blog"][..]] {
        let home = home_of(repositories).await;
        let state = &home.office.state;
        state
            .chat
            .send(
                OWNER_DESK,
                &SendMessage {
                    conversation_id: None,
                    ..message("Hello", "")
                },
            )
            .unwrap();
        until("the session starts", || !home.office.claude.started().is_empty()).await;

        let options = home.office.claude.started().remove(0);
        let permissions = options.settings.unwrap()["permissions"].clone();
        let root = home.folder.path().display().to_string();
        assert_eq!(permissions["additionalDirectories"], serde_json::json!([root]));
        assert_eq!(permissions["deny"][0], format!("Read(/{root}/.state/**)"));
        let does_both = options.append_system_prompt.contains("You are Aysel, whoever");
        assert_eq!(does_both, repositories.len() == 1);
    }
}

#[tokio::test]
async fn seats_the_coordinator_of_every_repository_beside_the_master() {
    let home = home_of(&["shop", "blog"]).await;

    let plan = home.office.state.floor_plan.current();

    let seated: Vec<_> = plan.occupants.iter().map(describe).collect();
    assert_eq!(
        seated,
        [
            ("coordinator".to_owned(), Some("Aysel".to_owned()), None, true),
            ("shop-coordinator".to_owned(), None, Some("shop".to_owned()), false),
            ("blog-coordinator".to_owned(), None, Some("blog".to_owned()), false),
        ]
    );
    let rooms: Vec<_> = plan.occupants.iter().map(|seated| &seated.room_id).collect();
    assert!(
        rooms.iter().all(|room| *room == rooms[0]),
        "they sit together: {rooms:?}"
    );
}

#[tokio::test]
async fn takes_what_is_written_to_a_repositorys_coordinator_to_the_master() {
    let home = home_of(&["shop", "blog"]).await;
    let state = &home.office.state;
    let mut events = home.office.events().subscribe().receiver;

    let sent = state
        .chat
        .send(OWNER_DESK, &message("Add a wish list", "blog-coordinator"))
        .unwrap();
    assert_eq!(sent.conversation_id, None);
    let said = loop {
        if let OfficeEvent::ChatMessage(said) = events.recv().await.unwrap() {
            break said;
        }
    };
    assert_eq!(
        (said.text.as_str(), said.conversation_id),
        ("blog: Add a wish list", None)
    );

    state.superadmin.claim("octocat").unwrap();
    state
        .chat
        .send(OWNER_DESK, &message("Add a wish list", "blog-coordinator"))
        .unwrap();
    let waiting = state.work.tools.store.incoming().unwrap();
    assert_eq!(waiting[0].place, OwnerPlace::Project("blog".to_owned()));
    assert_eq!(waiting[0].text, "Add a wish list");
}

#[tokio::test]
async fn seats_every_repositorys_own_agents_in_its_own_rooms() {
    let home = home_with_reviewers().await;

    let plan = home.office.state.floor_plan.current();

    let seated: Vec<_> = plan
        .occupants
        .iter()
        .filter_map(|desk| Some((desk.id.as_str(), desk.room_id.as_str(), desk.repository.as_deref()?)))
        .collect();
    assert_eq!(
        seated,
        [
            ("shop:reviewer", "shop:quality", "shop"),
            ("blog:reviewer", "blog:lobby", "blog")
        ]
    );
    let rooms: Vec<_> = plan.rooms.iter().map(|room| room.id.as_str()).collect();
    assert_eq!(rooms, ["shop:quality", "blog:lobby", "founders", "lobby"]);
}

#[tokio::test]
async fn shows_agents_that_come_or_go_while_it_runs_and_nothing_when_all_is_as_it_was() {
    let home = home_with_reviewers().await;
    let loader = &home.office.state.hiring.floor_plan_loader;
    let mut events = home.office.events().subscribe().receiver;

    loader.follow().unwrap();
    assert!(events.try_recv().is_err());

    std::fs::remove_file(home.folder.path().join("repos/blog/.claude/agents/reviewer.md")).unwrap();
    loader.follow().unwrap();
    let Ok(OfficeEvent::FloorPlanChanged { floor_plan }) = events.try_recv() else {
        panic!("the change isn't shown");
    };
    assert!(floor_plan.occupants.iter().all(|desk| desk.id != "blog:reviewer"));
}

#[tokio::test]
async fn talks_with_a_repositorys_agent_in_its_own_repository() {
    let home = home_with_reviewers().await;
    let state = &home.office.state;

    let sent = state
        .chat
        .send(OWNER_DESK, &message("What do you check?", "shop:reviewer"))
        .unwrap();
    assert_eq!(sent.conversation_id.as_deref(), Some("shop:reviewer"));
    until("the session starts", || !home.office.claude.started().is_empty()).await;

    let options = home.office.claude.started().remove(0);
    let root = home.folder.path();
    assert_eq!(options.cwd, root.join("repos/shop"));
    assert_eq!(options.agent.as_deref(), Some("reviewer"));
    assert_eq!(options.backup_model.as_deref(), Some("haiku"));
    let denied = options.settings.unwrap()["permissions"]["deny"].to_string();
    for closed in ["repos/blog", ".state"] {
        assert!(denied.contains(&root.join(closed).display().to_string()), "{denied}");
    }
    assert!(!denied.contains("repos/shop"), "{denied}");
}

#[tokio::test]
async fn draws_who_an_agent_of_a_repository_starts_at_the_desk_there() {
    let home = home_with_reviewers().await;
    let floor_plan = &home.office.state.floor_plan;

    for (lead, agent, desk) in [
        ("shop-coordinator", "reviewer", "shop:reviewer"),
        ("blog:reviewer", "reviewer", "blog:reviewer"),
        ("blog:reviewer", "Explore", "Explore"),
        ("coordinator", "reviewer", "reviewer"),
    ] {
        assert_eq!(floor_plan.seat_beside(lead, agent).occupant.id, desk);
    }
}

#[tokio::test]
async fn tells_who_sits_at_a_desk_and_what_a_coordinator_has_open() {
    let home = home_with_reviewers().await;
    let state = &home.office.state;
    let store = &state.work.tools.store;
    store.add_feature(Feature::new("shop", "add a wish list")).unwrap();
    let over = Feature {
        state: FeatureState::Shipped,
        ..Feature::new("shop", "add a cart")
    };
    store.add_feature(over).unwrap();
    store.add_feature(Feature::new("blog", "add a search")).unwrap();
    let details = |id: &str| {
        let plan = state.floor_plan.current();
        let desk = plan.occupants.iter().find(|desk| desk.id == id).unwrap();
        read_desk_details(state, desk).unwrap()
    };
    let open = |details: &DeskDetails| -> Vec<String> {
        let features = details.features.as_ref().unwrap();
        features.iter().map(|feature| feature.title.clone()).collect()
    };

    let reviewer = details("shop:reviewer");
    assert_eq!(reviewer.about.as_deref(), Some("Reviews."));
    assert_eq!(reviewer.backup_model.as_deref(), Some("haiku"));
    assert_eq!((reviewer.features, reviewer.since), (None, None));
    let master = details("coordinator");
    assert!(master.about.unwrap().contains("passes what you ask for"));
    assert_eq!(open(&details("coordinator")), ["add a wish list", "add a search"]);
    assert_eq!(open(&details("shop-coordinator")), ["add a wish list"]);

    state.events.publish(OfficeEvent::WorkStarted {
        actor_id: "shop:reviewer".to_owned(),
        task_id: "one".to_owned(),
        assignment: "Looks".to_owned(),
    });
    assert!(details("shop:reviewer").since.is_some());
    assert_eq!(details("shop:reviewer").running_model, None);
    state.events.work().note_model("shop:reviewer", "claude-haiku-5-5");
    assert_eq!(
        details("shop:reviewer").running_model.as_deref(),
        Some("claude-haiku-5-5")
    );
}

const LOG: &str = "2026-12-31T11:00:07.981382Z ERROR request failed error=no name left to give
2026-12-31T11:01:00.000000Z  WARN the clone failed repository=\"example-org/blog\"
2026-12-31T11:02:00.000000Z  WARN a project can't be prepared yet project=\"shop\" token=abc
2026-12-31T11:03:00.000000Z  INFO the Discord server is ready roles=4
";

#[tokio::test]
async fn gives_the_offices_log_to_all_and_a_repositorys_agent_nothing_of_the_others() {
    let home = home_with_reviewers().await;
    let state = &home.office.state;
    let file = &state.work.tools.log_file;
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, LOG).unwrap();
    let claude = &home.office.claude;
    let hello = SendMessage {
        conversation_id: None,
        ..message("Hello", "")
    };
    state.chat.send(OWNER_DESK, &hello).unwrap();
    until("the master starts", || claude.started().len() == 1).await;
    state.chat.send(OWNER_DESK, &message("Hello", "shop:reviewer")).unwrap();
    until("the reviewer starts", || claude.started().len() == 2).await;
    let read = async |session: usize, arguments: Value| {
        let call = json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "read_log", "arguments": arguments }
        });
        let answer = claude.write_to_mcp_server(session, "log", &call).await.unwrap();
        answer["result"]["content"][0]["text"].as_str().unwrap().to_owned()
    };

    let master = read(0, json!({})).await;
    assert!(
        master.contains("no name left") && master.contains("example-org/blog"),
        "{master}"
    );
    assert!(
        master.contains("token=[hidden]") && !master.contains("roles=4"),
        "{master}"
    );
    assert!(read(0, json!({ "everything": true })).await.contains("roles=4"));
    let found = read(0, json!({ "search": "Request FAILED" })).await;
    assert!(found.contains("no name left") && !found.contains("clone"), "{found}");

    let reviewer = read(1, json!({})).await;
    assert!(
        reviewer.contains("no name left") && reviewer.contains("project=\"shop\""),
        "{reviewer}"
    );
    assert!(!reviewer.contains("blog"), "{reviewer}");
}
