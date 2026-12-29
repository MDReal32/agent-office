mod support;

use agent_office::database::open_office_database::open_office_database;
use agent_office::events::office_event::OfficeEvent;
use agent_office::floor_plan::occupant::Occupant;
use agent_office::office::send_message::SendMessage;
use agent_office::work::owner::owner_place::OwnerPlace;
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
