mod support;

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use agent_office::events::office_event::OfficeEvent;
use agent_office::work::tasks::feature_state::FeatureState;
use agent_office::work::tasks::task_state::TaskState;
use futures_util::FutureExt;
use serde_json::{Value, json};

use support::play_good_agent::{build_report, finished, play_good_agent};
use support::scripted_claude::Script;
use support::work_office::WorkOffice;

const INTEGRATION: &str = "agent-office/integration";

const BRAIN: &str = "agent-office/integration:.claude/office/project-brain.md";

fn good_agents() -> Script {
    Arc::new(|turn| play_good_agent(turn).boxed())
}

#[tokio::test(flavor = "multi_thread")]
async fn takes_a_line_to_a_tested_feature_and_never_touches_the_base_branch() {
    let office = WorkOffice::start(good_agents());
    let main = office.remote(&["rev-parse", "main"]);
    let id = office.ask_for("add a wish list");

    office.work_until(|office| office.has_passed(id)).await;

    assert_eq!(
        office.claude.steps(),
        ["learn", "plan", "build", "review", "test"],
        "each part is done once, by another agent"
    );
    assert_eq!(office.remote(&["rev-parse", "main"]), main);
    let files = office.remote(&["ls-tree", "-r", "--name-only", INTEGRATION]);
    assert!(files.contains("wishes-"), "{files}");
    assert!(
        files.contains("e2e/wishes.spec.ts"),
        "the tester's test is kept: {files}"
    );
    let brain = office.remote(&["show", BRAIN]);
    assert!(brain.contains("A shop for books."), "{brain}");
    assert!(brain.contains("Keep it in a file"), "{brain}");
    let mut internal = office.github.calls_to(&["pr", "create"]);
    internal.retain(|call| call.contains(&INTEGRATION.to_owned()));
    assert_eq!(internal.len(), 1, "{internal:?}");
    assert!(office.github.calls_to(&["pr", "merge"]).is_empty());
    assert!(office.told().is_empty(), "nothing the owner has to hear yet");
    let feature = office.feature(id);
    assert_eq!(
        feature.risks,
        ["It was tested on the office's machine only: the project has no alpha."]
    );
    assert_eq!(feature.tests[0].not_verified, ["A list of a thousand wishes."]);
    assert!(feature.unchecked.is_empty());
    assert_eq!(feature.tests[0].screenshots.len(), 1);

    let test = &office.claude.turns()[4];
    assert!(
        !test.prompt.contains("The list is kept."),
        "the builder's words stay away"
    );
    assert!(test.prompt.contains("- Nobody tried a slow phone."));
    let sessions: Vec<_> = office
        .claude
        .turns()
        .iter()
        .map(|turn| turn.session_id.clone())
        .collect();
    assert_ne!(sessions[2], sessions[3], "nobody reviews their own work");
}

#[tokio::test(flavor = "multi_thread")]
async fn keeps_each_rejection_as_a_rule_the_builder_must_check() {
    let reviews = Arc::new(AtomicUsize::new(0));
    let office = WorkOffice::start(Arc::new(move |turn| {
        let is_first = turn.step() == "review" && reviews.fetch_add(1, Ordering::Relaxed) == 0;
        async move {
            if is_first {
                return finished(&json!({
                    "verdict": "reject",
                    "reasons": [{ "problem": "An empty wish is kept.", "rule": "Refuse empty input.", "file": "wishes.txt" }],
                    "red_flags": [],
                    "summary": "Not yet.",
                    "checks": "ran",
                }));
            }
            play_good_agent(turn).await
        }
        .boxed()
    }));
    let id = office.ask_for("add a wish list");

    office.work_until(|office| office.has_passed(id)).await;

    assert_eq!(
        office.claude.steps(),
        ["learn", "plan", "build", "review", "build", "review", "test"]
    );
    assert!(office.remote(&["show", BRAIN]).contains("Refuse empty input."));
    let fix = office.claude.turns()[4].clone();
    assert!(fix.prompt.contains("An empty wish is kept."), "{}", fix.prompt);
    assert!(fix.prompt.contains("Refuse empty input."), "{}", fix.prompt);
    assert_eq!(office.github.calls_to(&["pr", "comment"]).len(), 1);
    assert_eq!(office.github.calls_to(&["pr", "create"]).len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn keeps_the_builder_off_the_testers_tests() {
    let office = WorkOffice::start(Arc::new(|turn| {
        async move {
            if turn.step() != "build" {
                return play_good_agent(turn).await;
            }
            let test = turn.folder.join("e2e/first.spec.ts");
            assert!(!turn.may_use("Write", json!({ "file_path": test })).await);
            let sandbox = turn.options.settings.as_ref().unwrap()["sandbox"].to_string();
            assert!(sandbox.contains("e2e"), "{sandbox}");
            if test.exists() {
                std::fs::remove_file(test).unwrap();
            }
            turn.write("app.txt", "a wish\n");

            finished(&build_report(&turn.prompt))
        }
        .boxed()
    }));
    let id = office.ask_for("add a wish list");

    office
        .work_until(|office| office.feature(id).state == FeatureState::Parked)
        .await;

    let task = office.task("Keep the list");
    assert_eq!(task.state, TaskState::Parked);
    assert!(!office.claude.steps().contains(&"review"));
    let second = office
        .claude
        .turns()
        .into_iter()
        .filter(|turn| turn.step() == "build")
        .nth(1)
        .unwrap();
    assert!(
        second
            .prompt
            .contains("only the tester changes them: e2e/first.spec.ts")
    );
    let files = office.remote(&["ls-tree", "-r", "--name-only", INTEGRATION]);
    assert!(files.contains("e2e/first.spec.ts"));
}

#[tokio::test(flavor = "multi_thread")]
async fn parks_a_task_that_keeps_failing_and_goes_on_with_the_next_feature() {
    let office = WorkOffice::start(Arc::new(|turn| {
        async move {
            if turn.place == "2-build" {
                return Some(json!({ "outcome": "stuck", "note": { "done": "", "next": "no stamps", "failed_attempts": "" }, "report": {} }));
            }
            let is_stamps = turn.step() == "plan" && turn.prompt.contains("add stamps");
            let mut answer = play_good_agent(turn).await?;
            if is_stamps {
                answer["report"]["tasks"][0]["title"] = Value::from("Keep the stamps");
            }

            Some(answer)
        }
        .boxed()
    }));
    let stamps = office.ask_for("add stamps");
    let wishes = office.ask_for("add a wish list");

    office.work_until(|office| office.has_passed(wishes)).await;

    assert_eq!(office.feature(stamps).state, FeatureState::Parked);
    let tries: Vec<_> = office
        .claude
        .turns()
        .into_iter()
        .filter(|turn| turn.place == "2-build")
        .collect();
    assert_eq!(tries.len(), 4);
    assert_eq!(tries[3].options.resume, None, "the last try is a fresh agent's");
    let told = office.told();
    let parked: Vec<_> = told
        .iter()
        .filter(|text| text.contains("is stuck and I need you"))
        .collect();
    assert_eq!(parked.len(), 1, "{told:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn sends_a_bug_back_to_a_builder_and_tests_again() {
    let tests = Arc::new(AtomicUsize::new(0));
    let office = WorkOffice::start(Arc::new(move |turn| {
        let is_first = turn.step() == "test" && tests.fetch_add(1, Ordering::Relaxed) == 0;
        async move {
            let answer = play_good_agent(turn).await?;
            if !is_first {
                return Some(answer);
            }

            finished(&json!({
                "verdict": "fail",
                "tried": ["Added two wishes."],
                "bugs": [{ "title": "The second wish is lost", "steps": "Add two.", "expected": "Both stay.", "actual": "One stays." }],
                "not_verified": [],
                "blocked_by": "",
            }))
        }
        .boxed()
    }));
    let id = office.ask_for("add a wish list");

    office.work_until(|office| office.has_passed(id)).await;

    assert_eq!(
        office.claude.steps(),
        ["learn", "plan", "build", "review", "test", "build", "review", "test"]
    );
    assert!(office.task("The second wish is lost").is_bug);
    let passed: Vec<bool> = office.feature(id).tests.iter().map(|test| test.passed).collect();
    assert_eq!(passed, [false, true]);
}

#[tokio::test(flavor = "multi_thread")]
async fn takes_no_pass_from_a_tester_who_never_used_the_app() {
    let office = WorkOffice::start(Arc::new(|turn| {
        async move {
            if turn.step() == "test" {
                return finished(&json!({
                    "verdict": "pass", "tried": ["Ran the test suite."], "bugs": [], "not_verified": [], "blocked_by": "",
                }));
            }
            play_good_agent(turn).await
        }
        .boxed()
    }));
    let said = Arc::new(Mutex::new(Vec::new()));
    let mut events = office.state.events.subscribe().receiver;
    tokio::spawn({
        let said = said.clone();
        async move {
            while let Ok(event) = events.recv().await {
                if let OfficeEvent::WorkFinished { summary, .. } = event {
                    said.lock().unwrap().push(summary);
                }
            }
        }
    });
    let id = office.ask_for("add a wish list");

    office
        .work_until(|office| office.feature(id).state == FeatureState::Parked)
        .await;

    assert_eq!(office.feature(id).passed_commit, None);
    let said: Vec<String> = said.lock().unwrap().clone();
    assert!(said.iter().any(|text| text.starts_with("Looked at it")), "{said:?}");
    assert!(!said.iter().any(|text| text.starts_with("Tested it")), "{said:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn passes_a_feature_that_is_only_to_look_at_once_the_tester_opened_it() {
    for (address, seen, passes) in [
        (Some("http://localhost:4000/health"), "It answers ok.", true),
        (Some("http://localhost:4000/health"), "", false),
        (None, "It answers ok.", false),
    ] {
        let office =
            WorkOffice::start(Arc::new(move |turn| {
                async move {
                if turn.step() == "test" {
                    if let Some(address) = address {
                        assert!(turn.may_use("mcp__browser__browser_navigate", json!({ "url": address })).await);
                    }
                    return finished(&json!({
                        "verdict": "pass", "tried": ["Opened it."], "bugs": [], "not_verified": [], "blocked_by": "",
                        "only_to_look_at": seen,
                    }));
                }
                play_good_agent(turn).await
            }
            .boxed()
            }));
        let id = office.ask_for("say whether the app is healthy");

        office
            .work_until(|office| office.has_passed(id) || office.feature(id).state == FeatureState::Parked)
            .await;

        assert_eq!(office.has_passed(id), passes, "{address:?} {seen:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn merges_nothing_whose_checks_could_not_run_and_tells_the_owner_what_is_missing() {
    let can_run = Arc::new(AtomicBool::new(false));
    let office = WorkOffice::start({
        let can_run = can_run.clone();
        Arc::new(move |turn| {
            let can_run = can_run.load(Ordering::Relaxed);
            async move {
                if turn.step() == "review" && !can_run {
                    return finished(&json!({
                        "verdict": "approve",
                        "reasons": [],
                        "red_flags": [],
                        "summary": "It reads well.",
                        "checks": "blocked",
                        "checks_not_run": "API_URL isn't set.",
                    }));
                }
                play_good_agent(turn).await
            }
            .boxed()
        })
    });
    let id = office.ask_for("add a wish list");

    office
        .work_until(|office| office.feature(id).state == FeatureState::Parked)
        .await;

    assert_eq!(
        office.claude.steps(),
        ["learn", "plan", "build", "review", "review"],
        "another look, then the owner"
    );
    let files = office.remote(&["ls-tree", "-r", "--name-only", INTEGRATION]);
    assert!(!files.contains("wishes-"), "{files}");
    let told = office.told();
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].contains("API_URL isn't set. When it's sorted"), "{told:?}");

    can_run.store(true, Ordering::Relaxed);
    office.say(&format!("resume #{id}")).await;
    office.work_until(|office| office.has_passed(id)).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn puts_a_projects_rules_in_order_once_and_keeps_every_word() {
    let office = WorkOffice::start(Arc::new(|turn| {
        async move {
            let is_learning = turn.step() == "learn";
            if is_learning {
                assert!(turn.prompt.contains("- .claude/rules/git.md"), "{}", turn.prompt);
            }
            let mut answer = play_good_agent(turn).await?;
            if is_learning {
                answer["report"]["rules"] = json!({
                    "scoped": [
                        { "file": ".claude/rules/docs.md", "paths": ["docs/**/*.md", "guides/**/*.md"] },
                        { "file": ".claude/rules/git.md", "paths": ["nothing/here/**"] },
                    ],
                    "moved": [{ "heading": "## Writing", "file": ".claude/rules/writing.md", "paths": [] }],
                });
            }
            Some(answer)
        }
        .boxed()
    }));
    for (path, text) in [
        ("docs/guide.md", "# Guide\n"),
        (".claude/rules/docs.md", "# Docs\n\n- Short sentences.\n"),
        (".claude/rules/git.md", "# Git\n\n- Small commits.\n"),
        ("CLAUDE.md", "# Shop\n\nSells books.\n\n## Writing\n\n- In English.\n"),
    ] {
        office.owner_commits(path, text);
    }
    let first = office.ask_for("add a wish list");
    office.work_until(|office| office.has_passed(first)).await;

    let show = |path: &str| office.remote(&["show", &format!("{INTEGRATION}:{path}")]);
    assert_eq!(
        show(".claude/rules/docs.md"),
        "---\npaths:\n  - \"docs/**/*.md\"\n  - \"guides/**/*.md\"\n---\n\n# Docs\n\n- Short sentences."
    );
    assert_eq!(show(".claude/rules/git.md"), "# Git\n\n- Small commits.");
    assert_eq!(show(".claude/rules/writing.md"), "## Writing\n\n- In English.");
    assert_eq!(show("CLAUDE.md"), "# Shop\n\nSells books.");
    let thread = office.thread(first);
    assert!(
        thread
            .iter()
            .any(|(_, text)| text.contains("No rule was cut or changed.")),
        "{thread:?}"
    );

    let second = office.ask_for("add a gift card");
    office.work_until(|office| office.has_passed(second)).await;
    let learned = office.claude.steps().iter().filter(|step| **step == "learn").count();
    assert_eq!(learned, 1, "only the first load puts them in order");
}
