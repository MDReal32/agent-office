mod support;

use std::time::Duration;

use agent_office::events::chat_message_event::ChatMessageEvent;
use agent_office::events::office_event::OfficeEvent;
use agent_office::roster::draw_template_person::draw_template_person;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use support::agents::{researcher, with};
use support::constants::{API, OFFICE_CONFIG_FILE};
use support::fake_programs::PULL_REQUEST_URL;
use support::occupant::occupant;
use support::roster_office::RosterOffice;

const HIRES: &str = "/roster/hires";
const HR_AGENT_FILE: &str = include_str!("../starting-agents/hr.md");
const ANNOUNCEMENT: &str = "I'm hiring Leyla as the researcher.";
const RESEARCHER_FILE: &str = ".claude/agents/researcher.md";

async fn start() -> RosterOffice {
    let office = RosterOffice::start().await;
    let (hr, _) = draw_template_person(HR_AGENT_FILE, "hr").unwrap();
    office.write_file(".claude/agents/hr.md", &hr);
    office.office.claude.set_answer(description());

    office
}

fn description() -> Value {
    json!({
        "branch": "feat/agents/researcher",
        "commitMessage": "feat(agents): add the researcher",
        "title": "Add the researcher",
        "body": "Adds Leyla, who reads papers.",
        "announcement": ANNOUNCEMENT
    })
}

fn draft() -> Value {
    json!({ "roomId": "lab", "agent": researcher() })
}

async fn hire(office: &RosterOffice) -> (StatusCode, Value) {
    office.send(Method::POST, HIRES, Some(&draft())).await
}

#[tokio::test]
async fn has_hr_write_the_pull_request_opens_it_and_leaves_the_checkout_alone() {
    let office = start().await;
    let config = office.read_file(OFFICE_CONFIG_FILE);

    let (status, pull_request) = hire(&office).await;

    assert_eq!(status, StatusCode::CREATED, "{pull_request}");
    assert_eq!(pull_request, json!({ "number": 7, "url": PULL_REQUEST_URL }));
    assert!(!office.has_file(RESEARCHER_FILE));
    assert_eq!(office.read_file(OFFICE_CONFIG_FILE), config);
    let programs = &office.office.programs;
    assert!(programs.read_committed(RESEARCHER_FILE).contains("name: researcher"));
    assert!(programs.read_committed(OFFICE_CONFIG_FILE).contains("lab: [research]"));
    let options = office.office.claude.started().pop().unwrap();
    assert_eq!(options.setting_sources, ["project"]);
    assert!(options.append_system_prompt.contains("You look after that team"));
    assert_eq!(options.system_prompt, None);
    assert_eq!(options.tools.unwrap(), ["Read", "Grep", "Glob"]);
    assert_eq!(
        programs.calls_to(&["git", "commit"]),
        [["git", "commit", "-m", "feat(agents): add the researcher"]]
    );
    assert_eq!(
        programs.calls_to(&["git", "push"]),
        [["git", "push", "--set-upstream", "origin", "feat/agents/researcher"]]
    );
    let created = programs.calls_to(&["gh", "pr", "create"]).pop().unwrap().join(" ");
    assert!(created.contains("--base main --head feat/agents/researcher"));
    assert_eq!(programs.calls_to(&["git", "worktree", "remove"]).len(), 1);
}

#[tokio::test]
async fn seats_the_agent_as_being_hired_and_has_hr_announce_the_pull_request() {
    let office = start().await;
    let mut events = office.office.events().subscribe().receiver;

    assert_eq!(hire(&office).await.0, StatusCode::CREATED);

    let floor_plan = office.floor_plan().await;
    let seated = occupant(&floor_plan, "researcher").unwrap();
    assert_eq!(seated["roomId"], "lab");
    assert_eq!(seated["hiring"], json!({ "number": 7, "url": PULL_REQUEST_URL }));
    let announced = std::iter::from_fn(|| events.try_recv().ok()).any(|event| {
        event
            == OfficeEvent::ChatMessage(ChatMessageEvent {
                actor_id: "hr".to_owned(),
                text: format!("{ANNOUNCEMENT}\n\n{PULL_REQUEST_URL}"),
                conversation_id: Some("hr".to_owned()),
                image_ids: None,
            })
    });
    assert!(announced);
}

#[tokio::test]
async fn refuses_hiring_an_agent_twice_and_an_agent_the_workspace_has() {
    let office = start().await;
    let (first, second) = tokio::join!(hire(&office), hire(&office));
    let mut statuses = [first.0, second.0];
    statuses.sort();
    assert_eq!(statuses, [StatusCode::CREATED, StatusCode::CONFLICT]);
    assert_eq!(hire(&office).await.0, StatusCode::CONFLICT);
    let saved = json!({
        "roomId": "management",
        "agent": with(researcher(), json!({ "id": "ba-assistant" }))
    });
    let (status, _) = office.send(Method::POST, HIRES, Some(&saved)).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(office.office.programs.calls_to(&["gh", "pr", "create"]).len(), 1);
}

#[tokio::test]
async fn cleans_up_and_seats_nobody_when_the_pull_request_cannot_be_opened() {
    let office = start().await;
    office.office.programs.fail("git push");

    let (status, answer) = hire(&office).await;

    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert!(answer["message"].as_str().unwrap().contains("it broke"), "{answer}");
    let programs = &office.office.programs;
    assert_eq!(programs.calls_to(&["git", "worktree", "remove"]).len(), 1);
    assert_eq!(
        programs.calls_to(&["git", "branch", "-D"]),
        [["git", "branch", "-D", "feat/agents/researcher"]]
    );
    assert!(occupant(&office.floor_plan().await, "researcher").is_none());
}

#[tokio::test]
async fn refuses_a_branch_hr_may_not_name_before_git_does_anything() {
    let office = start().await;
    for branch in ["main", "--force", "feat/a b"] {
        office
            .office
            .claude
            .set_answer(with(description(), json!({ "branch": branch })));

        assert_eq!(hire(&office).await.0, StatusCode::BAD_GATEWAY, "{branch}");
    }
    assert!(office.office.programs.calls_to(&["git", "worktree"]).is_empty());
}

#[tokio::test]
async fn lets_go_of_a_hire_whose_pull_request_was_closed() {
    let office = start().await;
    tokio::time::pause();
    assert_eq!(hire(&office).await.0, StatusCode::CREATED);

    tokio::time::sleep(Duration::from_secs(61)).await;
    assert!(occupant(&office.floor_plan().await, "researcher").is_some());
    office.office.programs.set_pull_request_state("CLOSED");
    tokio::time::sleep(Duration::from_secs(61)).await;

    assert!(occupant(&office.floor_plan().await, "researcher").is_none());
    assert_eq!(hire(&office).await.0, StatusCode::CREATED);
}

#[tokio::test]
async fn seats_a_hire_as_any_agent_once_its_file_is_in_the_workspace() {
    let office = start().await;
    tokio::time::pause();
    assert_eq!(hire(&office).await.0, StatusCode::CREATED);
    let committed = office.office.programs.read_committed(RESEARCHER_FILE);
    office.write_file(RESEARCHER_FILE, &committed);

    tokio::time::sleep(Duration::from_secs(61)).await;

    let floor_plan = office.floor_plan().await;
    let seated = occupant(&floor_plan, "researcher").unwrap();
    assert_eq!(seated.get("hiring"), None);
}

#[tokio::test]
async fn hires_an_agent_for_anyone_signed_in_and_nobody_else() {
    let office = start().await;
    let path = format!("{API}{HIRES}");

    let stranger = office
        .office
        .request(Method::POST, &path, "Bearer made-up", Some(&draft()))
        .await;
    assert_eq!(stranger.status, StatusCode::UNAUTHORIZED);
    let member = office
        .office
        .request(Method::POST, &path, &office.member, Some(&draft()))
        .await;
    assert_eq!(member.status, StatusCode::CREATED);
    assert!(occupant(&office.floor_plan().await, "researcher").is_some());
}
