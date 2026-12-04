mod support;

use std::path::Path;

use agent_office::events::office_event::OfficeEvent;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use support::constants::{API, TEST_WORKSPACE};
use support::copy_test_workspace::copy_test_workspace;
use support::fake_github::FakeGithub;
use support::test_office::TestOffice;

const OFFICE_CONFIG_FILE: &str = ".claude/office/office.yml";

struct RosterOffice {
    office: TestOffice,
    workspace: tempfile::TempDir,
    superadmin: String,
    member: String,
    _github: FakeGithub,
}

impl RosterOffice {
    async fn start() -> Self {
        let workspace = copy_test_workspace();
        let config_file = workspace.path().join(OFFICE_CONFIG_FILE);
        let config = std::fs::read_to_string(&config_file).unwrap();
        std::fs::write(&config_file, format!("# The test workspace's office.\n{config}")).unwrap();
        let github = FakeGithub::start().await;
        let office = TestOffice::start_in_workspace(workspace.path(), github.endpoints());
        let superadmin = bearer(&office.sign_in("member-code").await);
        let member = bearer(&office.sign_in("second-member-code").await);

        Self {
            office,
            workspace,
            superadmin,
            member,
            _github: github,
        }
    }

    async fn send(&self, method: Method, path: &str, body: Option<&Value>) -> (StatusCode, Value) {
        let response = self
            .office
            .request(method, &format!("{API}{path}"), &self.superadmin, body)
            .await;

        (response.status, response.body)
    }

    async fn floor_plan(&self) -> Value {
        let (status, floor_plan) = self.send(Method::GET, "/floor-plan", None).await;
        assert_eq!(status, StatusCode::OK);

        floor_plan
    }

    fn read_file(&self, path: &str) -> String {
        std::fs::read_to_string(self.workspace.path().join(path)).unwrap()
    }

    fn write_file(&self, path: &str, text: &str) {
        std::fs::write(self.workspace.path().join(path), text).unwrap();
    }

    fn has_file(&self, path: &str) -> bool {
        self.workspace.path().join(path).exists()
    }
}

fn bearer(session: &Value) -> String {
    format!("Bearer {}", session["accessToken"].as_str().unwrap())
}

fn leyla() -> Value {
    json!({
        "name": "Leyla",
        "gender": "female",
        "look": {
            "skin": "#f1c7a5",
            "hair": "bun",
            "hairColor": "#1c1917",
            "top": "#0d9488",
            "bottom": "#1e293b",
            "glasses": true,
            "beard": false
        }
    })
}

fn researcher() -> Value {
    json!({
        "id": "researcher",
        "description": "Reads papers and sums them up.",
        "department": "research",
        "model": "sonnet",
        "tools": ["Read", "Grep", "WebSearch"],
        "person": leyla(),
        "instructions": "You are the office's researcher."
    })
}

fn with(base: Value, changes: Value) -> Value {
    let mut merged = base;
    for (key, value) in changes.as_object().unwrap() {
        merged[key] = value.clone();
    }

    merged
}

fn occupant<'a>(floor_plan: &'a Value, id: &str) -> Option<&'a Value> {
    floor_plan["occupants"]
        .as_array()
        .unwrap()
        .iter()
        .find(|occupant| occupant["id"] == id)
}

#[tokio::test]
async fn shows_the_superadmin_the_workspace_rooms_agents_and_coordinator() {
    let office = RosterOffice::start().await;

    let (status, roster) = office.send(Method::GET, "/roster", None).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        roster["rooms"],
        json!([
            {"id": "management", "departments": ["pm", "ba"]},
            {"id": "lab", "departments": []}
        ])
    );
    assert_eq!(roster["coordinator"], "pm-coordinator");
    let agents = roster["agents"].as_array().unwrap();
    assert_eq!(agents.len(), 1);
    assert_eq!(agents[0]["id"], "ba-assistant");
    assert_eq!(agents[0]["description"], "");
    assert_eq!(agents[0]["department"], "ba");
    assert_eq!(agents[0]["model"], Value::Null);
    assert_eq!(agents[0]["tools"], json!([]));
    assert_eq!(agents[0]["person"]["name"], "Nigar");
    assert_eq!(agents[0]["instructions"], "The test workspace's business analyst.\n");
}

#[tokio::test]
async fn refuses_anyone_but_the_superadmin() {
    let office = RosterOffice::start().await;
    let as_member = |method: Method, path: &str, body: Option<Value>| {
        let path = format!("{API}{path}");
        let member = office.member.clone();
        let office = &office.office;
        async move { office.request(method, &path, &member, body.as_ref()).await.status }
    };

    assert_eq!(as_member(Method::GET, "/roster", None).await, StatusCode::FORBIDDEN);
    assert_eq!(
        as_member(Method::POST, "/roster/agents", Some(researcher())).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        as_member(Method::DELETE, "/roster/rooms/lab", None).await,
        StatusCode::FORBIDDEN
    );
    assert!(office.read_file(OFFICE_CONFIG_FILE).contains("lab: []"));
}

#[tokio::test]
async fn adds_an_agent_file_and_seats_it_at_once_on_every_open_page() {
    let office = RosterOffice::start().await;
    let mut events = office.office.events().subscribe().receiver;

    let (status, _) = office
        .send(
            Method::PUT,
            "/roster/rooms/lab",
            Some(&json!({"id": "lab", "departments": ["research"]})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, created) = office.send(Method::POST, "/roster/agents", Some(&researcher())).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created, researcher());

    assert_eq!(
        office.read_file(".claude/agents/researcher.md"),
        [
            "---",
            "name: researcher",
            "description: Reads papers and sums them up.",
            "department: research",
            "model: sonnet",
            "tools: Read, Grep, WebSearch",
            "person:",
            "  name: Leyla",
            "  gender: female",
            "  look:",
            "    skin: '#f1c7a5'",
            "    hair: bun",
            "    hairColor: '#1c1917'",
            "    top: '#0d9488'",
            "    bottom: '#1e293b'",
            "    glasses: true",
            "    beard: false",
            "---",
            "",
            "You are the office's researcher.",
            ""
        ]
        .join("\n")
    );
    let floor_plan = office.floor_plan().await;
    assert_eq!(
        occupant(&floor_plan, "researcher"),
        Some(&json!({
            "id": "researcher",
            "kind": "agent",
            "roomId": "lab",
            "department": "research",
            "person": leyla()
        }))
    );
    let mut last_event = None;
    while let Ok(event) = events.try_recv() {
        last_event = Some(event);
    }
    let Some(OfficeEvent::FloorPlanChanged { floor_plan: published }) = last_event else {
        panic!("the floor plan's change was not published");
    };
    assert_eq!(serde_json::to_value(published).unwrap(), floor_plan);
}

#[tokio::test]
async fn changes_an_agent_keeping_the_settings_the_page_does_not_edit() {
    let office = RosterOffice::start().await;
    let agent_file = ".claude/agents/ba-assistant.md";
    office.write_file(
        agent_file,
        &office
            .read_file(agent_file)
            .replacen("---\n", "---\ndisallowedTools: mcp__*\n", 1),
    );
    let mut changes = with(researcher(), json!({"department": "pm", "person": null, "tools": []}));
    changes.as_object_mut().unwrap().remove("id");

    let (status, updated) = office
        .send(Method::PUT, "/roster/agents/ba-assistant", Some(&changes))
        .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated, with(changes, json!({"id": "ba-assistant"})));
    let text = office.read_file(agent_file);
    assert!(
        text.starts_with("---\ndisallowedTools: mcp__*\nname: ba-assistant\n"),
        "{text}"
    );
    assert!(!text.contains("person:"), "{text}");
    assert!(!text.contains("tools: "), "{text}");
    let floor_plan = office.floor_plan().await;
    let changed = occupant(&floor_plan, "ba-assistant").unwrap();
    assert_eq!(changed["roomId"], "management");
    assert_eq!(changed["department"], "pm");
    assert_eq!(changed["person"], Value::Null);
}

#[tokio::test]
async fn removes_an_agent_file_and_its_desk() {
    let office = RosterOffice::start().await;

    let (status, _) = office.send(Method::DELETE, "/roster/agents/ba-assistant", None).await;

    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(!office.has_file(".claude/agents/ba-assistant.md"));
    assert_eq!(occupant(&office.floor_plan().await, "ba-assistant"), None);
    let (status, _) = office.send(Method::DELETE, "/roster/agents/ba-assistant", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn keeps_hr_which_is_built_in_and_can_be_changed_but_not_removed() {
    let office = RosterOffice::start().await;
    let starting_hr = Path::new(env!("CARGO_MANIFEST_DIR")).join("starting-agents/hr.md");
    office.write_file(".claude/agents/hr.md", &std::fs::read_to_string(starting_hr).unwrap());

    let (status, _) = office.send(Method::DELETE, "/roster/agents/hr", None).await;

    assert_eq!(status, StatusCode::CONFLICT);
    assert!(office.has_file(".claude/agents/hr.md"));
}

#[tokio::test]
async fn refuses_an_agent_that_exists_takes_the_coordinator_name_or_an_office_desk() {
    let office = RosterOffice::start().await;
    let bearded = with(
        leyla(),
        json!({"look": with(leyla()["look"].clone(), json!({"beard": true}))}),
    );
    let refused = [
        (json!({"id": "ba-assistant"}), StatusCode::CONFLICT),
        (json!({"id": "pm-coordinator"}), StatusCode::CONFLICT),
        (json!({"id": "session-1234"}), StatusCode::CONFLICT),
        (json!({"id": "founder-octocat"}), StatusCode::CONFLICT),
        (json!({"id": "Not An Id"}), StatusCode::BAD_REQUEST),
        (json!({"id": "bearded", "person": bearded}), StatusCode::BAD_REQUEST),
        (json!({"id": "extra", "extra": true}), StatusCode::BAD_REQUEST),
    ];

    for (changes, expected) in refused {
        let agent = with(researcher(), changes.clone());
        let (status, _) = office.send(Method::POST, "/roster/agents", Some(&agent)).await;
        assert_eq!(status, expected, "{changes}");
    }
    assert!(!office.has_file(".claude/agents/bearded.md"));
}

#[tokio::test]
async fn adds_renames_and_removes_rooms_keeping_the_rest_of_office_yml_as_it_was() {
    let office = RosterOffice::start().await;
    let room = |id: &str, departments: &[&str]| json!({"id": id, "departments": departments});

    let (status, _) = office
        .send(Method::POST, "/roster/rooms", Some(&room("studio", &["design"])))
        .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, _) = office
        .send(Method::PUT, "/roster/rooms/management", Some(&room("office", &["pm"])))
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = office.send(Method::DELETE, "/roster/rooms/lab", None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let config = office.read_file(OFFICE_CONFIG_FILE);
    let original = std::fs::read_to_string(Path::new(TEST_WORKSPACE).join(OFFICE_CONFIG_FILE)).unwrap();
    assert_eq!(
        config,
        format!(
            "# The test workspace's office.\n{}",
            original.replace(
                "  management: [pm, ba]\n  lab: []\n",
                "  office: [pm]\n  studio: [design]\n"
            )
        )
    );
    let floor_plan = office.floor_plan().await;
    let room_ids: Vec<&Value> = floor_plan["rooms"]
        .as_array()
        .unwrap()
        .iter()
        .map(|room| &room["id"])
        .collect();
    assert_eq!(room_ids, ["office", "studio", "founders", "lobby"]);
    let moved = occupant(&floor_plan, "ba-assistant").unwrap();
    assert_eq!(moved["roomId"], "lobby");
    assert_eq!(moved["department"], "ba");
}

#[tokio::test]
async fn refuses_a_room_that_exists_an_office_room_name_or_a_department_another_room_holds() {
    let office = RosterOffice::start().await;
    let config = office.read_file(OFFICE_CONFIG_FILE);
    let refused = [
        (
            Method::POST,
            "/roster/rooms",
            json!({"id": "lab", "departments": []}),
            StatusCode::CONFLICT,
        ),
        (
            Method::POST,
            "/roster/rooms",
            json!({"id": "lobby", "departments": []}),
            StatusCode::CONFLICT,
        ),
        (
            Method::POST,
            "/roster/rooms",
            json!({"id": "studio", "departments": ["ba"]}),
            StatusCode::CONFLICT,
        ),
        (
            Method::PUT,
            "/roster/rooms/attic",
            json!({"id": "attic", "departments": []}),
            StatusCode::NOT_FOUND,
        ),
        (
            Method::PUT,
            "/roster/rooms/lab",
            json!({"id": "management", "departments": []}),
            StatusCode::CONFLICT,
        ),
        (
            Method::POST,
            "/roster/rooms",
            json!({"id": "studio", "departments": ["x", "x"]}),
            StatusCode::BAD_REQUEST,
        ),
    ];

    for (method, path, room, expected) in refused {
        let (status, _) = office.send(method, path, Some(&room)).await;
        assert_eq!(status, expected, "{path} {room}");
    }
    assert_eq!(office.read_file(OFFICE_CONFIG_FILE), config);
}
