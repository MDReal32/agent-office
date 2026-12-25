mod support;

use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use axum::response::Response;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use support::constants::{API, OFFICE_HOST};
use support::fake_github::FakeGithub;
use support::test_office::TestOffice;

async fn start_office() -> (TestOffice, FakeGithub, String) {
    let github = FakeGithub::start().await;
    let office = TestOffice::start(github.endpoints());
    let session = office.sign_in("member-code").await;
    let authorization = format!("Bearer {}", session["accessToken"].as_str().unwrap());

    (office, github, authorization)
}

async fn read_floor_plan(office: &TestOffice, authorization: &str) -> Value {
    let response = office.get(&format!("{API}/floor-plan"), Some(authorization)).await;
    assert_eq!(response.status, StatusCode::OK, "{}", response.text);

    response.body
}

async fn open_event_stream(office: &TestOffice, authorization: &str) -> Response {
    let request = Request::get(format!("{API}/events"))
        .header(header::HOST, OFFICE_HOST)
        .header(header::AUTHORIZATION, authorization)
        .body(Body::empty())
        .unwrap();
    let response = office.send_raw(request).await;
    assert_eq!(response.status(), StatusCode::OK);

    response
}

async fn read_frame(stream: &mut Response) -> String {
    let frame = stream.body_mut().frame().await.unwrap().unwrap().into_data().unwrap();

    String::from_utf8_lossy(&frame).into_owned()
}

fn founders(floor_plan: &Value) -> Vec<Value> {
    floor_plan["occupants"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|occupant| occupant["roomId"] == "founders")
        .cloned()
        .collect()
}

#[tokio::test]
async fn returns_the_floor_plan_built_from_the_workspace_rooms_and_agent_files() {
    let (office, _github, authorization) = start_office().await;

    let floor_plan = read_floor_plan(&office, &authorization).await;

    let rooms = floor_plan["rooms"].as_array().unwrap();
    assert!(rooms.contains(&json!({ "id": "management", "kind": "department" })));
    assert!(rooms.contains(&json!({ "id": "lab", "kind": "department" })));
    assert!(!rooms.contains(&json!({ "id": "ba", "kind": "department" })));
    let occupant = |id: &str| {
        floor_plan["occupants"]
            .as_array()
            .unwrap()
            .iter()
            .find(|occupant| occupant["id"] == id)
            .cloned()
    };
    let ba = occupant("ba-assistant").unwrap();
    assert_eq!(
        (&ba["kind"], &ba["roomId"], &ba["department"]),
        (&json!("agent"), &json!("management"), &json!("ba"))
    );
    assert_eq!(
        (&ba["person"]["name"], &ba["person"]["gender"]),
        (&json!("Nigar"), &json!("female"))
    );
    let coordinator = occupant("pm-coordinator").unwrap();
    assert_eq!(
        (&coordinator["roomId"], &coordinator["department"]),
        (&json!("management"), &json!("pm"))
    );
    assert_eq!(coordinator["person"]["name"], "Aysel");
    assert_eq!(occupant("Explore"), None);
}

#[tokio::test]
async fn starts_with_an_empty_founders_room_and_seats_each_member_at_a_desk_of_their_own_as_they_enter() {
    let (office, github, authorization) = start_office().await;
    assert_eq!(
        founders(&read_floor_plan(&office, &authorization).await),
        Vec::<Value>::new()
    );
    let second = office.sign_in("second-member-code").await;
    let second_authorization = format!("Bearer {}", second["accessToken"].as_str().unwrap());

    let mut first_page = open_event_stream(&office, &authorization).await;
    let first_event = read_frame(&mut first_page).await;
    let second_event = read_frame(&mut first_page).await;
    let second_page = open_event_stream(&office, &second_authorization).await;
    let floor_plan = read_floor_plan(&office, &authorization).await;
    drop((first_page, second_page));

    assert!(
        first_event.starts_with("data: {\"type\":\"floor-plan.changed\""),
        "{first_event}"
    );
    assert!(
        second_event.starts_with("data: {\"type\":\"occupant.arrived\""),
        "{second_event}"
    );
    assert_eq!(
        founders(&floor_plan),
        vec![
            json!({ "id": "founder-octocat", "kind": "person", "roomId": "founders", "department": null, "person": null }),
            json!({ "id": "founder-hubot", "kind": "person", "roomId": "founders", "department": null, "person": null }),
        ]
    );
    assert_eq!(floor_plan["present"], json!(["founder-octocat", "founder-hubot"]));
    assert!(github.calls().iter().any(|call| call.path == "/user"));
}

#[tokio::test]
async fn counts_a_founder_away_only_once_their_last_stream_has_been_closed_for_the_grace() {
    let (office, _github, authorization) = start_office().await;
    tokio::time::pause();
    let first_tab = open_event_stream(&office, &authorization).await;
    let second_tab = open_event_stream(&office, &authorization).await;

    drop(first_tab);
    tokio::time::sleep(Duration::from_secs(11)).await;
    assert_eq!(
        read_floor_plan(&office, &authorization).await["present"],
        json!(["founder-octocat"])
    );

    drop(second_tab);
    tokio::time::sleep(Duration::from_secs(5)).await;
    let reloaded = open_event_stream(&office, &authorization).await;
    tokio::time::sleep(Duration::from_secs(11)).await;
    assert_eq!(
        read_floor_plan(&office, &authorization).await["present"],
        json!(["founder-octocat"])
    );

    drop(reloaded);
    tokio::time::sleep(Duration::from_secs(11)).await;
    assert_eq!(read_floor_plan(&office, &authorization).await["present"], json!([]));
}
