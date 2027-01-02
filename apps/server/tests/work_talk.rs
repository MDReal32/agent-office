mod support;

use std::sync::Arc;

use agent_office::work::talk::settle_question::settle_question;
use agent_office::work::talk::speaker::Speaker;
use agent_office::work::talk::talk_message::TalkMessage;
use agent_office::work::tasks::feature_state::FeatureState;
use agent_office::work::tasks::task_state::TaskState;
use futures_util::FutureExt;
use serde_json::{Value, json};

use support::play_good_agent::play_good_agent;
use support::scripted_claude::Script;
use support::scripted_turn::ScriptedTurn;
use support::work_office::{SHOP, WorkOffice};

const BRAIN: &str = "agent-office/integration:.claude/office/project-brain.md";

const QUESTION: &str = "Should a wish without a title be kept?";

const HOUR: i64 = 3600;

fn waiting() -> Option<Value> {
    Some(json!({
        "outcome": "waiting",
        "note": { "done": "the list", "next": "wishes without a title", "failed_attempts": "" },
        "report": {},
    }))
}

fn silence() -> Option<Value> {
    Some(json!({ "text": "", "is_answer": false }))
}

fn says(text: &str, to: Option<&str>, is_answer: bool) -> Option<Value> {
    let mut reply = json!({ "text": text, "is_answer": is_answer });
    if let Some(to) = to {
        reply["to"] = json!(to);
    }

    Some(reply)
}

/// A builder that asks once, waits, and decides when somebody answered.
async fn build_after_an_answer(turn: ScriptedTurn, to: Option<&'static str>) -> Option<Value> {
    let thread = turn.use_thread_tool("read_thread", json!({ "older": true })).await;
    if !thread.contains(QUESTION) {
        let question = match to {
            Some(to) => json!({ "text": QUESTION, "to": to }),
            None => json!({ "text": QUESTION }),
        };
        let answer = turn.use_thread_tool("ask", question).await;
        assert!(answer.starts_with("Asked."), "{answer}\n{thread}");

        return waiting();
    }
    if !thread.contains("owner: ") {
        turn.use_thread_tool(
            "decide",
            json!({ "decision": "Untitled wishes are kept.", "reason": "The reviewer knows of old ones." }),
        )
        .await;
    }

    play_good_agent(turn).await
}

fn asking_builder(to: Option<&'static str>, reply: fn(&ScriptedTurn) -> Option<Value>) -> Script {
    Arc::new(move |turn| {
        async move {
            match turn.step() {
                "build" => build_after_an_answer(turn, to).await,
                "reply" => reply(&turn),
                _ => play_good_agent(turn).await,
            }
        }
        .boxed()
    })
}

fn is_the(turn: &ScriptedTurn, role: &str) -> bool {
    turn.options
        .append_system_prompt
        .starts_with(&format!("You are the {role}."))
}

#[tokio::test(flavor = "multi_thread")]
async fn asks_a_colleague_and_closes_with_a_decision_the_brain_keeps() {
    let office = WorkOffice::start(asking_builder(Some("reviewer"), |turn| {
        assert!(is_the(turn, "reviewer"));
        assert_eq!(turn.options.tools.as_ref().unwrap(), &["Read", "Grep", "Glob"]);
        assert!(turn.prompt.contains(QUESTION));

        says("Keep them, there are old ones.", None, true)
    }));
    let id = office.ask_for("add a wish list");

    office.work_until(|office| office.has_passed(id)).await;

    assert_eq!(
        office.claude.steps(),
        ["learn", "plan", "build", "reply", "build", "review", "test"]
    );
    let thread = office.thread(id);
    let talk: Vec<_> = thread.iter().map(|(who, text)| (*who, text.as_str())).collect();
    assert_eq!(talk[1], ("builder", QUESTION));
    assert_eq!(talk[2], ("reviewer", "Keep them, there are old ones."));
    assert_eq!(
        talk[3],
        (
            "builder",
            "Decided: Untitled wishes are kept. Why: The reviewer knows of old ones."
        )
    );
    assert!(
        talk[4].1.starts_with("“Keep the list” is ready for review."),
        "{talk:?}"
    );
    assert!(office.remote(&["show", BRAIN]).contains("Untitled wishes are kept."));
    assert!(
        office
            .feature(id)
            .decisions
            .iter()
            .any(|decision| decision.decision == "Untitled wishes are kept."),
        "the release names it"
    );
    assert!(office.told().is_empty(), "the owner hears nothing of it");
    let talk = |event: &Value| {
        event["taskId"].as_str().is_some_and(|id| id.starts_with("work-talk-")) && event["actorId"] == "reviewer"
    };
    let drawn: Vec<Value> = office.events().into_iter().filter(talk).collect();
    let kinds: Vec<&str> = drawn.iter().filter_map(|event| event["type"].as_str()).collect();
    assert_eq!(
        kinds,
        ["work.started", "work.finished"],
        "they are at work while they write"
    );
    assert_eq!(drawn[0]["taskId"], drawn[1]["taskId"]);
    let test = office.claude.turns().pop().unwrap();
    assert!(
        !test.prompt.contains(QUESTION),
        "the tester doesn't learn how it was built"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn lets_colleagues_disagree_until_who_asked_decides() {
    let office = WorkOffice::start(Arc::new(|turn| {
        async move {
            let thread = match turn.step() {
                "build" => turn.use_thread_tool("read_thread", json!({ "older": true })).await,
                _ => turn.prompt.clone(),
            };
            match turn.step() {
                "build" if thread.contains("a hint is enough") && !thread.contains("People would lose") => {
                    turn.use_thread_tool("say", json!({ "text": "People would lose them.", "to": "coordinator" }))
                        .await;

                    waiting()
                }
                "build" => build_after_an_answer(turn, Some("reviewer")).await,
                "reply" if is_the(&turn, "reviewer") => says("No, a hint is enough.", None, true),
                "reply" => says("Right, keep them.", Some("builder"), false),
                _ => play_good_agent(turn).await,
            }
        }
        .boxed()
    }));
    let id = office.ask_for("add a wish list");

    office.work_until(|office| office.has_passed(id)).await;

    let speakers: Vec<_> = office.thread(id).iter().map(|(who, _)| *who).collect();
    assert_eq!(
        speakers[1..6],
        ["builder", "reviewer", "builder", "coordinator", "builder"]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn has_the_coordinator_speak_up_after_two_silent_minutes() {
    let config = SHOP.replace("work:\n", "work:\n  worktrees: on\n");
    let office = WorkOffice::start_with(
        &config,
        asking_builder(Some("reviewer"), |turn| {
            if is_the(turn, "coordinator") {
                assert!(turn.prompt.contains("nobody has answered yet"));

                return says("I don't know that one.", None, false);
            }
            if is_the(turn, "reviewer") && turn.prompt.contains("I don't know that one.") {
                return says("Then keep them.", None, true);
            }

            silence()
        }),
    );
    let id = office.ask_for("add a wish list");
    office
        .work_until(|office| office.claude.steps().contains(&"reply"))
        .await;
    let asked_at = office.state.work.tools.clock.now();
    office
        .work_until(|office| {
            office
                .thread(id)
                .iter()
                .any(|(who, text)| *who == "coordinator" && text.starts_with("I don't"))
        })
        .await;
    let waited = office.state.work.tools.clock.now() - asked_at;
    assert!((100..=200).contains(&waited), "it spoke up after {waited} seconds");

    office.work_until(|office| office.has_passed(id)).await;

    assert!(office.told().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn asks_the_owner_once_after_an_hour_and_works_on_the_next_feature_meanwhile() {
    let office = WorkOffice::start(asking_builder(None, |_| silence()));
    let id = office.ask_for("add a wish list");
    let next = office.ask_for("add gift cards");
    office
        .work_until(|office| office.feature(id).state == FeatureState::Parked)
        .await;

    let task = office.task("Keep the list");
    assert_eq!(task.state, TaskState::Parked);
    assert_eq!(task.reason.unwrap(), format!("it waits for an answer: {QUESTION}"));
    let told = office.told();
    assert_eq!(told.len(), 1, "one note, not a second one that it's stuck: {told:?}");
    assert!(
        told[0].contains("“Wish list”") && told[0].contains(QUESTION),
        "{told:?}"
    );
    office
        .work_until(|office| {
            office
                .tasks()
                .iter()
                .any(|task| task.feature_id == next && task.state == TaskState::Done)
        })
        .await;
    assert!(office.told().is_empty(), "it asks once");
    office
        .state
        .work
        .tools
        .store
        .change_feature(next, |feature| feature.state = FeatureState::Cancelled)
        .unwrap();

    let question = office.state.work.tools.talk.store.questions().unwrap()[0].id;
    settle(&office, question, "Keep them, and call them “A wish”.").await;
    office.work_until(|office| office.has_passed(id)).await;

    let thread = office.thread(id);
    assert!(thread.contains(&("owner", "Keep them, and call them “A wish”.".to_owned())));
    assert!(office.remote(&["show", BRAIN]).contains("call them “A wish”"));
    let resumed = office
        .claude
        .turns()
        .into_iter()
        .rfind(|turn| turn.step() == "build")
        .unwrap();
    assert!(resumed.prompt.contains("- owner: Keep them"), "{}", resumed.prompt);
}

async fn settle(office: &WorkOffice, id: i64, text: &str) {
    let tools = &office.state.work.tools;
    let question = tools.talk.store.question(id).unwrap().unwrap();
    let word = TalkMessage::new(question.feature_id, Speaker::Owner, text);
    settle_question(tools, &question, word).await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn counts_no_silence_while_the_office_may_not_speak() {
    let office = WorkOffice::start(asking_builder(None, |_| silence()));
    let id = office.ask_for("add a wish list");
    office.work_until(|office| office.task_waits("Keep the list")).await;

    office.claude.set_usage(0.0, 82.0);
    office.pass_time(HOUR);
    office.tick().await;
    for _ in 0..5 {
        office.pass_time(HOUR);
        office.tick().await;
    }
    let question = office.state.work.tools.talk.store.questions().unwrap().remove(0);
    assert!(question.silent_for < 120, "{question:?}");
    assert!(!office.claude.steps().contains(&"reply"));
    assert_eq!(office.feature(id).state, FeatureState::Active);
}

#[tokio::test(flavor = "multi_thread")]
async fn loses_no_question_when_the_office_restarts() {
    let mut office = WorkOffice::start(asking_builder(Some("reviewer"), |_| says("Keep them.", None, true)));
    let id = office.ask_for("add a wish list");
    office
        .work_until(|office| !office.state.work.tools.talk.store.questions().unwrap().is_empty())
        .await;

    office.restart().await;
    office.work_until(|office| office.has_passed(id)).await;

    let answers = office
        .thread(id)
        .iter()
        .filter(|(_, text)| text == "Keep them.")
        .count();
    assert_eq!(answers, 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn counts_waiting_for_nothing_as_a_failure() {
    let office = WorkOffice::start_with(
        SHOP,
        Arc::new(|turn| {
            async move {
                match turn.step() {
                    "build" => waiting(),
                    _ => play_good_agent(turn).await,
                }
            }
            .boxed()
        }),
    );
    let id = office.ask_for("add a wish list");

    office
        .work_until(|office| office.feature(id).state == FeatureState::Parked)
        .await;

    assert_eq!(office.task("Keep the list").state, TaskState::Parked);
    let builds = office.claude.steps().iter().filter(|step| **step == "build").count();
    assert_eq!(builds, 4, "three tries and a last one");
}

#[tokio::test(flavor = "multi_thread")]
async fn reminds_an_agent_that_ends_with_its_question_open() {
    let office = WorkOffice::start(Arc::new(|turn| {
        async move {
            if turn.step() == "build" && !turn.prompt.contains("still open") {
                turn.use_thread_tool("ask", json!({ "text": QUESTION })).await;
            }
            if turn.prompt.contains("Your question in the thread is still open") {
                let answer = turn
                    .use_thread_tool(
                        "decide",
                        json!({ "decision": "They stay.", "reason": "Nothing is lost." }),
                    )
                    .await;
                assert!(answer.starts_with("Closed"), "{answer}");
            }
            play_good_agent(turn).await
        }
        .boxed()
    }));
    let id = office.ask_for("add a wish list");

    office.work_until(|office| office.has_passed(id)).await;

    let closed: Vec<_> = office.state.work.tools.talk.store.questions().unwrap();
    assert!(closed.iter().all(|question| !question.is_open()));
    assert!(office.remote(&["show", BRAIN]).contains("They stay."));
}

/// The coordinator finds something missing once, however often it is asked.
fn finds_a_gap() -> Option<Value> {
    Some(json!({
        "text": "It isn't fit for phones yet.",
        "to": "tester",
        "is_answer": true,
        "gaps": [{
            "title": "Fit the page to phones",
            "description": "The page has no viewport.",
            "acceptance": "It is readable at 360 pixels.",
        }],
    }))
}

async fn wait_for_word(turn: &ScriptedTurn, word: &str) {
    for _ in 0..200 {
        if turn
            .use_thread_tool("read_thread", json!({ "older": true }))
            .await
            .contains(word)
        {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    panic!("nobody said “{word}”");
}

#[tokio::test(flavor = "multi_thread")]
async fn builds_what_the_coordinator_finds_missing_before_the_feature_passes() {
    let office = WorkOffice::start(Arc::new(|turn| {
        async move {
            match turn.step() {
                "test" => {
                    turn.use_thread_tool("say", json!({ "text": "Is it fit for phones?", "to": "coordinator" }))
                        .await;
                    wait_for_word(&turn, "It isn't fit for phones yet.").await;

                    play_good_agent(turn).await
                }
                "reply" => {
                    assert!(is_the(&turn, "coordinator"));
                    assert!(turn.prompt.contains("- Keep the list: done"), "{}", turn.prompt);

                    finds_a_gap()
                }
                _ => play_good_agent(turn).await,
            }
        }
        .boxed()
    }));
    let id = office.ask_for("add a wish list");

    office.work_until(|office| office.has_passed(id)).await;

    let steps: Vec<_> = office
        .claude
        .steps()
        .into_iter()
        .filter(|step| *step != "reply")
        .collect();
    assert_eq!(
        steps,
        ["learn", "plan", "build", "review", "test", "build", "review", "test"]
    );
    let gap = office.task("Fit the page to phones");
    assert_eq!(gap.state, TaskState::Done);
    assert_eq!(gap.acceptance, ["It is readable at 360 pixels."]);
    let gaps = office.tasks().iter().filter(|task| task.is_gap).count();
    assert_eq!(gaps, 1, "it is handed out once");
    assert!(
        office
            .thread(id)
            .contains(&("coordinator", "I made a task of it: Fit the page to phones".to_owned()))
    );
    assert!(office.told().is_empty(), "the owner hears nothing of it");
}

/// A question during the review is about work nobody has merged yet.
#[tokio::test(flavor = "multi_thread")]
async fn shows_the_work_under_review_and_builds_nothing_twice() {
    let office = WorkOffice::start(Arc::new(|turn| {
        async move {
            match turn.step() {
                "review" => {
                    turn.use_thread_tool("say", json!({ "text": "Is the list there?", "to": "coordinator" }))
                        .await;
                    wait_for_word(&turn, "It isn't fit for phones yet.").await;

                    play_good_agent(turn).await
                }
                "reply" => {
                    assert!(
                        turn.prompt
                            .contains("- Keep the list: built, in review, not merged yet"),
                        "{}",
                        turn.prompt
                    );
                    assert!(
                        turn.prompt.contains("shows the work on “Keep the list”"),
                        "{}",
                        turn.prompt
                    );
                    let holds_the_work = std::fs::read_dir(&turn.options.cwd)
                        .unwrap()
                        .any(|file| file.unwrap().file_name().to_string_lossy().starts_with("wishes-"));
                    assert!(holds_the_work, "it looks into the work it is asked about");

                    finds_a_gap()
                }
                _ => play_good_agent(turn).await,
            }
        }
        .boxed()
    }));
    let id = office.ask_for("add a wish list");

    office.work_until(|office| office.has_passed(id)).await;

    let built = office.task("Keep the list");
    let gap = office.task("Fit the page to phones");
    assert_eq!(gap.depends_on, [built.id], "it starts from the merged work");
    assert!(gap.description.contains("Look first whether it is there by now"));
}

/// Claude Code is a program in the folder it reads in, which `cat` stands for here.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn lets_a_colleague_finish_its_answer_when_the_step_ends_meanwhile() {
    let (began, mut begun) = tokio::sync::mpsc::unbounded_channel();
    let is_answering = Arc::new(tokio::sync::Semaphore::new(0));
    let office = WorkOffice::start(Arc::new(move |turn| {
        let (began, is_answering) = (began.clone(), is_answering.clone());
        async move {
            match turn.step() {
                "review" => {
                    turn.use_thread_tool("say", json!({ "text": "Is the list there?", "to": "coordinator" }))
                        .await;
                    is_answering.acquire().await.unwrap().forget();

                    play_good_agent(turn).await
                }
                "reply" => {
                    let mut reader = tokio::process::Command::new("cat")
                        .current_dir(&turn.options.cwd)
                        .stdin(std::process::Stdio::piped())
                        .kill_on_drop(true)
                        .spawn()
                        .unwrap();
                    began.send(reader.stdin.take()).unwrap();
                    is_answering.add_permits(1);

                    if reader.wait().await.unwrap().success() {
                        says("It is there.", None, true)
                    } else {
                        None
                    }
                }
                _ => play_good_agent(turn).await,
            }
        }
        .boxed()
    }));
    let id = office.ask_for("add a wish list");
    office.work_until(|office| office.has_passed(id)).await;

    drop(begun.recv().await);

    let answer = ("coordinator", "It is there.".to_owned());
    office.work_until(|office| office.thread(id).contains(&answer)).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn gives_the_tester_what_is_only_in_the_testers_own_tests() {
    let office = WorkOffice::start(Arc::new(|turn| {
        async move {
            match turn.step() {
                "build" => {
                    turn.use_thread_tool(
                        "say",
                        json!({ "text": "An old test expects a week.", "to": "coordinator" }),
                    )
                    .await;
                    wait_for_word(&turn, "The tester does that.").await;

                    play_good_agent(turn).await
                }
                "reply" => Some(json!({
                    "text": "The tester does that.",
                    "is_answer": true,
                    "gaps": [{
                        "title": "Update the old test",
                        "description": "It expects a week.",
                        "acceptance": "It expects two weeks.",
                        "is_for_tester": true,
                    }],
                })),
                _ => play_good_agent(turn).await,
            }
        }
        .boxed()
    }));
    let id = office.ask_for("keep wishes for two weeks");

    office.work_until(|office| office.has_passed(id)).await;

    assert!(office.tasks().iter().all(|task| !task.is_gap), "no builder can do it");
    let turns = office.claude.turns();
    let test = turns.iter().find(|turn| turn.step() == "test").unwrap();
    assert!(
        test.prompt
            .contains("- Update the old test: It expects a week. It expects two weeks."),
        "{}",
        test.prompt
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn gives_an_agent_its_brief_again_and_of_the_thread_only_what_is_new() {
    let office = WorkOffice::start(Arc::new(|turn| {
        async move {
            if turn.step() == "build" {
                assert_eq!(turn.use_thread_tool("read_brief", json!({})).await, turn.prompt);
                turn.use_thread_tool("say", json!({ "text": "The list goes left." }))
                    .await;
                let new = turn.use_thread_tool("read_thread", json!({})).await;
                assert_eq!(new, "Nobody has said anything new.");
                let older = turn.use_thread_tool("read_thread", json!({ "older": true })).await;
                assert!(older.contains("you: The list goes left."), "{older}");
                let log = turn.use_thread_tool("read_log", json!({})).await;
                assert_eq!(log, "The log has nothing like that.");
            }

            play_good_agent(turn).await
        }
        .boxed()
    }));
    let feature = office.ask_for("add a wish list");

    office.work_until(|office| office.has_passed(feature)).await;
}
