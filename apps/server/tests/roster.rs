mod support;

use std::path::Path;

use agent_office::events::office_event::OfficeEvent;
use agent_office::roster::draw_template_person::draw_template_person;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use support::agents::{agent_edit, leyla, researcher, with, without_id};
use support::constants::{API, OFFICE_CONFIG_FILE, TEST_WORKSPACE};
use support::occupant::occupant;
use support::roster_office::RosterOffice;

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
async fn shows_the_rooms_agents_and_templates_to_everyone_and_takes_changes_from_the_superadmin_only() {
    let office = RosterOffice::start().await;
    let as_member = |method: Method, path: &str, body: Option<Value>| {
        let path = format!("{API}{path}");
        let member = office.member.clone();
        let office = &office.office;
        async move { office.request(method, &path, &member, body.as_ref()).await.status }
    };

    assert_eq!(as_member(Method::GET, "/roster", None).await, StatusCode::OK);
    assert_eq!(as_member(Method::GET, "/roster/templates", None).await, StatusCode::OK);
    assert_eq!(
        as_member(Method::POST, "/roster/agents", Some(researcher())).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        as_member(
            Method::PUT,
            "/roster/agents/ba-assistant",
            Some(json!({ "roomId": "lab", "agent": researcher(), "replaces": { "roomId": "lab", "agent": researcher() } }))
        )
        .await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        as_member(Method::DELETE, "/roster/agents/ba-assistant", None).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        as_member(
            Method::POST,
            "/roster/rooms",
            Some(json!({ "id": "attic", "departments": [] }))
        )
        .await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        as_member(
            Method::PUT,
            "/roster/rooms/lab",
            Some(json!({
                "room": { "id": "lab", "departments": ["research"] },
                "replaces": { "id": "lab", "departments": [] }
            }))
        )
        .await,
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
            Some(&json!({
                "room": {"id": "lab", "departments": ["research"]},
                "replaces": {"id": "lab", "departments": []}
            })),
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
            "backup-model: opus",
            "effort: xhigh",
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
    let replay = office.office.events().subscribe().replay;
    assert!(
        !replay
            .iter()
            .any(|event| matches!(event, OfficeEvent::FloorPlanChanged { .. })),
        "a page that connects later would get this plan in place of a newer one"
    );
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
    let saved = office.agent_changes("ba-assistant").await;
    let changes = without_id(with(
        researcher(),
        json!({"department": "pm", "person": null, "tools": []}),
    ));

    let (status, updated) = office
        .send(
            Method::PUT,
            "/roster/agents/ba-assistant",
            Some(&agent_edit(Some("management"), &changes, Some("management"), &saved)),
        )
        .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated, with(changes, json!({"id": "ba-assistant"})));
    let text = office.read_file(agent_file);
    assert!(
        text.starts_with("---\ndisallowedTools: mcp__*\nname: ba-assistant\n"),
        "{text}"
    );
    assert!(
        text.contains("\nmodel: sonnet\nbackup-model: opus\neffort: xhigh\n"),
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
async fn leaves_an_agent_file_as_it_was_written_when_nothing_changed() {
    let office = RosterOffice::start().await;
    let written =
        "---\nname: ba-assistant # the analyst\ndescription: \"Asks why.\"\ndepartment: ba\n---\n\nYou analyse.\n";
    office.write_file(".claude/agents/ba-assistant.md", written);
    let unchanged = office.agent_changes("ba-assistant").await;

    let (status, _) = office
        .send(
            Method::PUT,
            "/roster/agents/ba-assistant",
            Some(&agent_edit(
                Some("management"),
                &unchanged,
                Some("management"),
                &unchanged,
            )),
        )
        .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(office.read_file(".claude/agents/ba-assistant.md"), written);
}

#[tokio::test]
async fn keeps_a_tool_with_a_comma_in_its_brackets_whole() {
    let office = RosterOffice::start().await;
    let tools = json!(["Read", "Bash(git add:*, git commit:*)"]);
    let agent = with(researcher(), json!({"tools": tools}));

    let (status, _) = office.send(Method::POST, "/roster/agents", Some(&agent)).await;

    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(office.agent_changes("researcher").await["tools"], tools);
}

#[tokio::test]
async fn refuses_an_edit_of_an_agent_changed_since_its_form_opened() {
    let office = RosterOffice::start().await;
    let path = "/roster/agents/ba-assistant";
    let opened = office.agent_changes("ba-assistant").await;
    let described = with(opened.clone(), json!({"description": "Asks why."}));
    let instructed = with(
        opened.clone(),
        json!({"description": "Asks when.", "instructions": "You ask when.\n"}),
    );

    let (first, _) = office
        .send(
            Method::PUT,
            path,
            Some(&agent_edit(Some("management"), &described, Some("management"), &opened)),
        )
        .await;
    let (second, refusal) = office
        .send(
            Method::PUT,
            path,
            Some(&agent_edit(Some("lab"), &instructed, Some("management"), &opened)),
        )
        .await;
    let (repeated, _) = office
        .send(
            Method::PUT,
            path,
            Some(&agent_edit(Some("management"), &described, Some("management"), &opened)),
        )
        .await;

    assert_eq!(
        (first, second, repeated),
        (StatusCode::OK, StatusCode::CONFLICT, StatusCode::OK)
    );
    assert!(refusal["message"].as_str().unwrap().contains("changed elsewhere"));
    assert_eq!(office.agent_changes("ba-assistant").await, described);
}

#[tokio::test]
async fn refuses_an_edit_of_a_room_changed_since_its_form_opened() {
    let office = RosterOffice::start().await;
    let room = |departments: &[&str]| json!({"id": "lab", "departments": departments});
    let save = |departments: &[&str]| json!({"room": room(departments), "replaces": room(&[])});

    let (first, _) = office
        .send(Method::PUT, "/roster/rooms/lab", Some(&save(&["one", "two"])))
        .await;
    let (second, _) = office
        .send(Method::PUT, "/roster/rooms/lab", Some(&save(&["one", "three"])))
        .await;

    assert_eq!((first, second), (StatusCode::OK, StatusCode::CONFLICT));
    assert!(office.read_file(OFFICE_CONFIG_FILE).contains("lab: [one, two]"));
}

#[tokio::test]
async fn seats_a_changed_agent_in_the_room_picked_for_its_department_as_the_room_is_now() {
    let office = RosterOffice::start().await;
    let path = "/roster/agents/ba-assistant";
    let opened = office.agent_changes("ba-assistant").await;
    let moved = with(
        opened.clone(),
        json!({"description": "Asks why.", "department": "research"}),
    );
    let lab = json!({"id": "lab", "departments": []});
    let changed_lab = json!({"id": "lab", "departments": ["qa"]});
    office
        .send(
            Method::PUT,
            "/roster/rooms/lab",
            Some(&json!({"room": changed_lab, "replaces": lab})),
        )
        .await;

    let (taken, _) = office
        .send(
            Method::PUT,
            path,
            Some(&agent_edit(
                Some("studio"),
                &with(opened.clone(), json!({"description": "Asks why.", "department": "qa"})),
                Some("management"),
                &opened,
            )),
        )
        .await;
    let (seated, _) = office
        .send(
            Method::PUT,
            path,
            Some(&agent_edit(Some("lab"), &moved, Some("management"), &opened)),
        )
        .await;

    assert_eq!((taken, seated), (StatusCode::CONFLICT, StatusCode::OK));
    assert!(office.read_file(OFFICE_CONFIG_FILE).contains("lab: [qa, research]"));
    assert_eq!(
        occupant(&office.floor_plan().await, "ba-assistant").unwrap()["roomId"],
        "lab"
    );
}

#[tokio::test]
async fn leaves_the_rooms_as_another_page_changed_them_when_an_edit_moves_no_agent() {
    let office = RosterOffice::start().await;
    let path = "/roster/agents/ba-assistant";
    let opened = office.agent_changes("ba-assistant").await;
    let described = with(opened.clone(), json!({"description": "Asks why."}));
    let instructed = with(described.clone(), json!({"instructions": "You ask when.\n"}));
    office
        .send(
            Method::PUT,
            "/roster/rooms/management",
            Some(&json!({
                "room": {"id": "management", "departments": ["pm"]},
                "replaces": {"id": "management", "departments": ["pm", "ba"]}
            })),
        )
        .await;
    let emptied = office.read_file(OFFICE_CONFIG_FILE);

    let (after_change, _) = office
        .send(
            Method::PUT,
            path,
            Some(&agent_edit(Some("management"), &described, Some("management"), &opened)),
        )
        .await;
    let kept = office.read_file(OFFICE_CONFIG_FILE);
    office.send(Method::DELETE, "/roster/rooms/management", None).await;
    let (after_removal, _) = office
        .send(
            Method::PUT,
            path,
            Some(&agent_edit(
                Some("management"),
                &instructed,
                Some("management"),
                &described,
            )),
        )
        .await;

    assert_eq!((after_change, after_removal), (StatusCode::OK, StatusCode::OK));
    assert_eq!(kept, emptied);
    assert!(!office.read_file(OFFICE_CONFIG_FILE).contains("management"));
    assert_eq!(office.agent_changes("ba-assistant").await, instructed);
}

#[tokio::test]
async fn refuses_to_move_an_agent_whose_room_changed_since_its_form_opened() {
    let office = RosterOffice::start().await;
    let opened = office.agent_changes("ba-assistant").await;
    let moved = with(
        opened.clone(),
        json!({"description": "Asks why.", "department": "design"}),
    );
    office
        .send(
            Method::PUT,
            "/roster/rooms/management",
            Some(&json!({
                "room": {"id": "planning", "departments": ["pm", "ba"]},
                "replaces": {"id": "management", "departments": ["pm", "ba"]}
            })),
        )
        .await;
    let config = office.read_file(OFFICE_CONFIG_FILE);

    let (status, refusal) = office
        .send(
            Method::PUT,
            "/roster/agents/ba-assistant",
            Some(&agent_edit(Some("management"), &moved, Some("management"), &opened)),
        )
        .await;

    assert_eq!(status, StatusCode::CONFLICT);
    assert!(
        refusal["message"]
            .as_str()
            .unwrap()
            .contains("the room of ba-assistant was changed elsewhere")
    );
    assert_eq!(office.read_file(OFFICE_CONFIG_FILE), config);
    assert_eq!(office.agent_changes("ba-assistant").await, opened);
}

#[tokio::test]
async fn adds_no_room_for_an_agent_removed_since_its_form_opened() {
    let office = RosterOffice::start().await;
    let config = office.read_file(OFFICE_CONFIG_FILE);
    let opened = office.agent_changes("ba-assistant").await;
    let moved = with(
        opened.clone(),
        json!({"description": "Asks why.", "department": "design"}),
    );
    office.send(Method::DELETE, "/roster/agents/ba-assistant", None).await;

    let (status, _) = office
        .send(
            Method::PUT,
            "/roster/agents/ba-assistant",
            Some(&agent_edit(Some("studio"), &moved, Some("management"), &opened)),
        )
        .await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(office.read_file(OFFICE_CONFIG_FILE), config);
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
    let (hr, _) = draw_template_person(&std::fs::read_to_string(starting_hr).unwrap(), "hr").unwrap();
    office.write_file(".claude/agents/hr.md", &hr);

    let (status, _) = office.send(Method::DELETE, "/roster/agents/hr", None).await;

    assert_eq!(status, StatusCode::CONFLICT);
    assert!(office.has_file(".claude/agents/hr.md"));
}

#[tokio::test]
async fn keeps_the_coordinator_which_can_be_changed_but_not_removed() {
    let office = RosterOffice::start().await;
    let coordinator = office.send(Method::GET, "/roster", None).await.1["coordinator"]
        .as_str()
        .unwrap()
        .to_owned();
    let file = format!(".claude/agents/{coordinator}.md");
    office.write_file(
        &file,
        &format!("---\nname: {coordinator}\ndescription: Plans.\n---\n\nPlan.\n"),
    );

    let (status, _) = office
        .send(Method::DELETE, &format!("/roster/agents/{coordinator}"), None)
        .await;

    assert_eq!(status, StatusCode::CONFLICT);
    assert!(office.has_file(&file));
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
        (json!({"id": "a".repeat(300)}), StatusCode::BAD_REQUEST),
        (json!({"id": "bearded", "person": bearded}), StatusCode::BAD_REQUEST),
        (json!({"id": "extra", "extra": true}), StatusCode::BAD_REQUEST),
        (json!({"id": "same", "backupModel": "sonnet"}), StatusCode::BAD_REQUEST),
        (
            json!({"id": "same", "backupModel": " sonnet "}),
            StatusCode::BAD_REQUEST,
        ),
        (
            json!({"id": "option", "backupModel": "--verbose"}),
            StatusCode::BAD_REQUEST,
        ),
        (
            json!({"id": "option", "model": "opus\neffort: low"}),
            StatusCode::BAD_REQUEST,
        ),
        (json!({"id": "eager", "effort": "extreme"}), StatusCode::BAD_REQUEST),
        (
            json!({"id": "wordy", "description": "a".repeat(5001)}),
            StatusCode::BAD_REQUEST,
        ),
        (
            json!({"id": "wordy", "instructions": "a".repeat(50_001)}),
            StatusCode::BAD_REQUEST,
        ),
        (
            json!({"id": "split", "tools": ["Read, Write"]}),
            StatusCode::BAD_REQUEST,
        ),
        (
            json!({"id": "unseen", "person": with(leyla(), json!({"name": "\u{200b}"}))}),
            StatusCode::BAD_REQUEST,
        ),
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
        .send(
            Method::PUT,
            "/roster/rooms/management",
            Some(&json!({"room": room("office", &["pm"]), "replaces": room("management", &["pm", "ba"])})),
        )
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
            json!({"room": {"id": "attic", "departments": []}, "replaces": {"id": "attic", "departments": []}}),
            StatusCode::NOT_FOUND,
        ),
        (
            Method::PUT,
            "/roster/rooms/lab",
            json!({"room": {"id": "management", "departments": []}, "replaces": {"id": "lab", "departments": []}}),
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

#[tokio::test]
async fn names_a_file_broken_by_hand_and_saves_no_edit_until_it_is_mended() {
    let office = RosterOffice::start().await;
    let config = office.read_file(OFFICE_CONFIG_FILE);
    office.write_file(".claude/agents/broken.md", "---\nname: [x\n---\nhi\n");
    let room = json!({"id": "design", "departments": []});

    let (roster_status, roster) = office.send(Method::GET, "/roster", None).await;
    let (room_status, _) = office.send(Method::POST, "/roster/rooms", Some(&room)).await;
    let (agent_status, _) = office.send(Method::POST, "/roster/agents", Some(&researcher())).await;

    assert_eq!(roster_status, StatusCode::CONFLICT);
    let message = roster["message"].as_str().unwrap();
    assert!(message.contains("broken.md is not valid"), "{message}");
    assert_eq!(
        (room_status, agent_status),
        (StatusCode::CONFLICT, StatusCode::CONFLICT)
    );
    assert_eq!(office.read_file(OFFICE_CONFIG_FILE), config);
    assert!(!office.has_file(".claude/agents/researcher.md"));

    office.write_file(".claude/agents/broken.md", "---\nname: mended\n---\nhi\n");
    let (mended_status, _) = office.send(Method::POST, "/roster/rooms", Some(&room)).await;

    assert_eq!(mended_status, StatusCode::CREATED);
}

#[tokio::test]
async fn offers_templates_that_are_created_as_they_are() {
    let office = RosterOffice::start().await;

    let (status, templates) = office.send(Method::GET, "/roster/templates", None).await;

    assert_eq!(status, StatusCode::OK);
    for template in templates.as_array().unwrap() {
        let (status, created) = office.send(Method::POST, "/roster/agents", Some(template)).await;
        assert_eq!(status, StatusCode::CREATED, "{created}");
        assert_eq!(created["id"], template["id"]);
    }
}
