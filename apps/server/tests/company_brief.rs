mod support;

use std::time::Duration;

use agent_office::brief::constants::COMPANY_BRIEF_FILE;
use agent_office::claude::constants::BACKUP_MODEL_PROMPT;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use support::constants::API;
use support::fake_claude::{HANG, LIMITED};
use support::roster_office::RosterOffice;

const BRIEF: &str = "/brief";

const STUDIES: &str = "/brief/studies";

const TOPIC: &str = "Prices of tea shops in Baku";

fn study_answers(topic: &str) -> [Value; 3] {
    [
        json!({ "topics": [topic] }),
        json!({ "findings": [{ "topic": topic, "finding": "A box costs 12 AZN.", "source": "https://example.com/tea" }] }),
        json!({
            "text": "# What we do\n\nWe sell tea. (fact: README.md)",
            "questions": [{ "question": "Who pays?", "why": "It decides the prices.", "guess": "The guest." }],
            "changes": "",
        }),
    ]
}

async fn study(office: &RosterOffice, answers: Value) -> Value {
    let (status, started) = office
        .send(Method::POST, STUDIES, Some(&json!({ "answers": answers })))
        .await;
    assert_eq!(status, StatusCode::ACCEPTED, "{started}");
    assert_eq!(started["study"]["status"], "running");

    settled(office, |study| study["status"] != "running").await
}

async fn settled(office: &RosterOffice, is_settled: impl Fn(&Value) -> bool) -> Value {
    for _ in 0..200 {
        let (_, overview) = office.send(Method::GET, BRIEF, None).await;
        if is_settled(&overview["study"]) {
            return overview;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the study never settled");
}

fn prompt(office: &RosterOffice, index: usize) -> String {
    office.office.claude.prompts()[index]["message"]["content"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[tokio::test]
async fn studies_the_workspace_and_the_web_in_sessions_that_never_have_both() {
    let office = RosterOffice::start().await;
    let (_, empty) = office.send(Method::GET, BRIEF, None).await;
    assert_eq!(empty["brief"], Value::Null);
    assert_eq!(empty["study"], json!({ "status": "idle" }));
    assert_eq!(empty["repositories"].as_array().unwrap().len(), 1);
    office.office.claude.set_next_answers(study_answers(TOPIC));

    let overview = study(&office, json!([])).await;

    assert_eq!(overview["study"], json!({ "status": "idle" }));
    assert_eq!(
        overview["brief"],
        json!({
            "text": "# What we do\n\nWe sell tea. (fact: README.md)",
            "questions": [
                { "question": "Who pays?", "why": "It decides the prices.", "guess": "The guest.", "answer": null }
            ],
            "changes": null,
        })
    );
    assert!(office.read_file(COMPANY_BRIEF_FILE).contains("We sell tea."));

    let started = office.office.claude.started();
    let [reading, research, writing] = started.as_slice() else {
        panic!("three sessions, not {}", started.len());
    };
    for session in [reading, writing] {
        assert_eq!(session.tools.as_ref().unwrap(), &["Read", "Grep", "Glob"]);
        assert!(session.allowed_tools.is_empty());
        let denied = &session.settings.as_ref().unwrap()["permissions"]["deny"];
        assert!(denied.as_array().unwrap().contains(&json!("Read(**/.env)")));
    }
    assert_eq!(research.tools.as_ref().unwrap(), &["WebSearch", "WebFetch"]);
    assert!(research.setting_sources.is_empty());
    assert_eq!(prompt(&office, 1), format!("- {TOPIC}"));
    assert!(prompt(&office, 0).contains("feat: sell tea by the box"));
    assert!(prompt(&office, 0).contains("works from Azerbaijan"));
    assert!(prompt(&office, 2).contains("A box costs 12 AZN."));
}

#[tokio::test]
async fn saves_the_brief_where_the_office_has_no_folder_yet() {
    let office = RosterOffice::start().await;
    std::fs::remove_dir_all(office.workspace.path().join(".claude/office")).unwrap();
    office.office.claude.set_next_answers(study_answers(TOPIC));

    let overview = study(&office, json!([])).await;

    assert_eq!(overview["study"], json!({ "status": "idle" }));
    assert!(office.read_file(COMPANY_BRIEF_FILE).contains("We sell tea."));
}

#[tokio::test]
async fn only_the_superadmin_has_every_repository_studied() {
    let office = RosterOffice::start().await;
    let route = format!("{API}{STUDIES}/all");
    let request = json!({ "scope": "missing" });

    let refused = office
        .office
        .request(Method::POST, &route, &office.member, Some(&request))
        .await;
    let (status, overview) = office.send(Method::POST, "/brief/studies/all", Some(&request)).await;
    let (unknown, _) = office.send(Method::GET, "/brief?repository=bakery", None).await;

    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    assert_eq!(status, StatusCode::ACCEPTED, "{overview}");
    assert_eq!(overview["repositories"][0]["study"]["status"], "waiting");
    assert_eq!(unknown, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn keeps_a_founders_answers_and_gives_them_to_the_next_study() {
    let office = RosterOffice::start().await;
    office.office.claude.set_next_answers(study_answers(TOPIC));
    study(&office, json!([])).await;
    office.office.claude.set_next_answers([json!({ "topics": [] })]);

    let failed = study(&office, json!([{ "question": "Who pays?", "answer": " The shop. " }])).await;

    assert_eq!(failed["study"]["status"], "failed");
    assert!(failed["study"]["reason"].as_str().unwrap().contains("topics"));
    assert_eq!(failed["brief"]["questions"][0]["answer"], "The shop.");
    assert!(prompt(&office, 3).contains("The shop."));
    let (status, _) = office
        .send(
            Method::POST,
            STUDIES,
            Some(&json!({ "answers": [{ "question": "Who else?", "answer": "Nobody" }] })),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn goes_on_with_the_backup_model_at_a_limit() {
    let office = RosterOffice::start().await;
    office.office.claude.set_next_answers(study_answers(LIMITED));

    let overview = study(&office, json!([])).await;

    assert_eq!(overview["study"]["status"], "idle", "{overview}");
    assert_eq!(office.office.claude.changed_models(), ["opus"]);
    assert_eq!(prompt(&office, 2), BACKUP_MODEL_PROMPT);
}

#[tokio::test]
async fn changes_nothing_while_a_study_runs() {
    let office = RosterOffice::start().await;
    office.office.claude.set_next_answers(study_answers(HANG));
    office
        .send(Method::POST, STUDIES, Some(&json!({ "answers": [] })))
        .await;
    settled(&office, |study| study["step"] == "researching").await;

    let (studied, _) = office
        .send(Method::POST, STUDIES, Some(&json!({ "answers": [] })))
        .await;
    let (edited, _) = office
        .send(Method::PUT, BRIEF, Some(&json!({ "text": "Tea", "replaces": null })))
        .await;

    assert_eq!((studied, edited), (StatusCode::CONFLICT, StatusCode::CONFLICT));
    assert!(!office.has_file(COMPANY_BRIEF_FILE));
}

#[tokio::test]
async fn saves_an_edit_only_over_the_text_it_was_made_from() {
    let office = RosterOffice::start().await;
    let edit = |text: &str, replaces: Value| json!({ "text": text, "replaces": replaces });

    let (status, saved) = office
        .send(Method::PUT, BRIEF, Some(&edit("We sell tea.", Value::Null)))
        .await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["brief"]["text"], "We sell tea.");

    let (stale, _) = office
        .send(Method::PUT, BRIEF, Some(&edit("We sell coffee.", Value::Null)))
        .await;
    let (blank, _) = office
        .send(Method::PUT, BRIEF, Some(&edit(" ", json!("We sell tea."))))
        .await;
    assert_eq!((stale, blank), (StatusCode::CONFLICT, StatusCode::BAD_REQUEST));

    office.write_file(COMPANY_BRIEF_FILE, "---\nquestions: 3\n---\nTea\n");
    let (broken, body) = office.send(Method::GET, BRIEF, None).await;
    assert_eq!(broken, StatusCode::CONFLICT);
    assert!(body["message"].as_str().unwrap().contains(COMPANY_BRIEF_FILE));
}

#[tokio::test]
async fn everyone_reads_it_and_only_the_superadmin_changes_it() {
    let office = RosterOffice::start().await;
    let send = |method: Method, path: &str, body: Option<Value>| {
        let (office, path) = (&office, format!("{API}{path}"));
        async move {
            office
                .office
                .request(method, &path, &office.member, body.as_ref())
                .await
                .status
        }
    };

    assert_eq!(send(Method::GET, BRIEF, None).await, StatusCode::OK);
    let edit = json!({ "text": "Tea", "replaces": null });
    assert_eq!(send(Method::PUT, BRIEF, Some(edit)).await, StatusCode::FORBIDDEN);
    let answers = json!({ "answers": [] });
    assert_eq!(send(Method::POST, STUDIES, Some(answers)).await, StatusCode::FORBIDDEN);
    assert!(office.office.claude.started().is_empty());
}
