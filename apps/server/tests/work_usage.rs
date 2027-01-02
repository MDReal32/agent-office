mod support;

use std::sync::Arc;

use agent_office::work::handoffs::handoff_ending::HandoffEnding;
use agent_office::work::steps::constants::SAVE_PROMPT;
use agent_office::work::talk::speaker::Speaker;
use agent_office::work::tasks::task_kind::TaskKind;
use agent_office::work::tasks::task_phase::TaskPhase;
use agent_office::work::tasks::task_state::TaskState;
use futures_util::FutureExt;
use serde_json::{Value, json};
use tokio::sync::Semaphore;

use support::play_good_agent::play_good_agent;
use support::scripted_claude::Script;
use support::work_office::{WorkOffice, git};

const REFRESH: i64 = 130;

fn good_agents() -> Script {
    Arc::new(|turn| play_good_agent(turn).boxed())
}

/// Good agents whose builder writes half its work and then waits for `gate`, whatever it is told.
fn slow_builder(gate: &Arc<Semaphore>) -> Script {
    let gate = gate.clone();

    Arc::new(move |turn| {
        let gate = gate.clone();
        async move {
            if turn.step() == "build" {
                turn.write("half.txt", "half of it\n");
                gate.acquire().await.unwrap().forget();
            }
            if turn.step() == "save" {
                return None;
            }
            play_good_agent(turn).await
        }
        .boxed()
    })
}

fn is_building(office: &WorkOffice) -> bool {
    office.claude.steps().contains(&"build")
}

fn has_started(office: &WorkOffice) -> bool {
    !office.claude.turns().is_empty()
}

#[tokio::test(flavor = "multi_thread")]
async fn starts_nothing_when_the_week_is_at_80_and_the_five_hours_at_0() {
    let office = WorkOffice::start(good_agents());
    office.claude.set_usage(0.0, 80.0);
    office.ask_for("add a wish list");

    for _ in 0..3 {
        office.tick().await;
        assert_eq!(office.state.work.running_count(), 0);
        office.pass_time(REFRESH);
    }

    assert!(office.claude.turns().is_empty());
    assert_eq!(office.tasks()[0].state, TaskState::Waiting);
    let told = office.told();
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].contains("5 hours: 0%, week: 80%"), "{told:?}");

    office.claude.set_usage(0.0, 74.0);
    office.pass_time(31 * 60);
    office.work_until(has_started).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn counts_missing_usage_as_unknown_and_not_as_nothing_used() {
    let office = WorkOffice::start(good_agents());
    office.claude.lose_usage();
    office.ask_for("add a wish list");

    for _ in 0..3 {
        office.tick().await;
        assert_eq!(office.state.work.running_count(), 0);
        office.pass_time(REFRESH);
    }
    assert!(office.claude.turns().is_empty());

    office.claude.have_no_windows();
    office.work_until(has_started).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn finishes_what_it_began_from_75_and_takes_no_new_job() {
    let gate = Arc::new(Semaphore::new(0));
    let office = WorkOffice::start(slow_builder(&gate));
    office.claude.set_usage(10.0, 10.0);
    office.ask_for("add a wish list");
    office.work_until(is_building).await;

    office.claude.set_usage(75.0, 10.0);
    office.pass_time(REFRESH);
    office.tick().await;
    gate.add_permits(10);
    let is_built = |office: &WorkOffice| {
        let tasks = office.tasks();
        let mut built = tasks.iter().filter(|task| task.kind == TaskKind::Build).peekable();

        built.peek().is_some() && built.all(|task| task.state == TaskState::Done)
    };
    office
        .work_until(|office| is_built(office) && office.state.work.running_count() == 0)
        .await;
    let steps = office.claude.steps();
    assert!(steps.contains(&"review"), "{steps:?}");

    for _ in 0..3 {
        office.tick().await;
        assert_eq!(office.state.work.running_count(), 0);
        office.pass_time(REFRESH);
    }
    assert_eq!(office.claude.steps(), steps);
    let test = office
        .tasks()
        .into_iter()
        .find(|task| task.kind == TaskKind::Test)
        .unwrap();
    assert_eq!(test.state, TaskState::Waiting);
    let told = office.told();
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(
        told[0].contains("takes no new jobs (5 hours: 75%, week: 10%)"),
        "{told:?}"
    );

    office.claude.set_usage(74.0, 10.0);
    office.pass_time(REFRESH * 5);
    office
        .work_until(|office| office.claude.steps().len() > steps.len())
        .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn runs_two_agents_at_most_from_70() {
    let gate = Arc::new(Semaphore::new(0));
    let office = WorkOffice::start(three_builders(&gate));
    office.ask_for("add a wish list");
    office.claude.set_usage(10.0, 70.0);

    office.work_until(is_building).await;
    for _ in 0..3 {
        office.tick().await;
    }
    assert_eq!(office.state.work.running_count(), 2);

    office.claude.set_usage(10.0, 69.0);
    office.pass_time(REFRESH);
    office.tick().await;
    assert_eq!(office.state.work.running_count(), 3);
}

fn three_builders(gate: &Arc<Semaphore>) -> Script {
    let slow = slow_builder(gate);

    Arc::new(move |turn| {
        let slow = slow.clone();
        async move {
            let is_plan = turn.step() == "plan";
            let answer = slow(turn).await;
            if !is_plan {
                return answer;
            }
            let mut answer = answer?;
            answer["report"]["tasks"] = ["One", "Two", "Three"]
                .iter()
                .map(|title| json!({ "title": title, "description": title, "acceptance": [title], "depends_on": [] }))
                .collect::<Value>();

            Some(answer)
        }
        .boxed()
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn lets_a_step_that_runs_at_80_end_and_starts_no_other() {
    let gate = Arc::new(Semaphore::new(0));
    let office = WorkOffice::start(slow_builder(&gate));
    office.ask_for("add a wish list");
    office.work_until(is_building).await;

    office.claude.set_usage(20.0, 80.0);
    office.pass_time(REFRESH);
    office.tick().await;
    assert_eq!(office.state.work.running_count(), 1);
    gate.add_permits(1);
    while office.state.work.running_count() > 0 {
        office.tick().await;
    }
    for _ in 0..3 {
        office.tick().await;
    }

    let task = office.task("Keep the list");
    assert_eq!(task.phase, TaskPhase::Review);
    assert_eq!(task.state, TaskState::Waiting);
    assert!(!office.claude.steps().contains(&"review"));
    assert!(!office.claude.steps().contains(&"save"));
}

#[tokio::test(flavor = "multi_thread")]
async fn saves_at_85_whatever_the_agent_does_and_goes_on_by_itself_after_a_restart_and_the_reset() {
    let gate = Arc::new(Semaphore::new(0));
    let work = "
work:
  save-minutes: 0
  parallel-agents: 1
  projects:
    shop:
      app:
        start: open index.html
        url: http://localhost:4000
      release-without-alpha: true
";
    let mut office = WorkOffice::start_with(work, slow_builder(&gate));
    let first = office.ask_for("add a wish list");
    office.work_until(is_building).await;
    let second = office.ask_for("add a search");
    office.told();

    office.claude.set_usage(85.0, 20.0);
    office.pass_time(REFRESH);
    while office.state.work.running_count() > 0 {
        office.tick().await;
    }

    let task = office.task("Keep the list");
    assert!(office.claude.turns().iter().any(|turn| turn.prompt == SAVE_PROMPT));
    assert_eq!(task.state, TaskState::Interrupted);
    assert!(task.session_id.is_some() && task.branch.is_some());
    let left = office.handoffs(&task, Speaker::Builder);
    assert_eq!((left.len(), left[0].ending), (1, HandoffEnding::Saved));
    let clone = task.clone.clone().unwrap();
    assert_eq!(git(&clone, &["status", "--porcelain"]), "");
    assert_eq!(git(&clone, &["show", "HEAD:half.txt"]), "half of it");
    let told = office.told();
    assert!(
        told.iter().any(|text| text.starts_with("We hit our Claude limit")),
        "{told:?}"
    );

    office.restart().await;
    assert_eq!(office.task("Keep the list"), task);
    let steps = office.claude.steps().len();
    office.tick().await;
    assert_eq!(office.state.work.running_count(), 0, "it still waits after a restart");

    office.claude.set_usage(80.0, 20.0);
    office.pass_time(31 * 60);
    office.tick().await;
    assert_eq!(
        office.state.work.running_count(),
        0,
        "both windows must be under 80 to go on"
    );

    office.claude.set_usage(0.0, 20.0);
    office.pass_time(31 * 60);
    gate.add_permits(10);
    office.work_until(|office| office.claude.steps().len() > steps).await;
    let resumed = office.claude.turns()[steps].clone();
    assert_eq!(resumed.step(), "build");
    assert_eq!(resumed.options.resume, None);
    assert_ne!(Some(resumed.session_id), task.session_id);
    assert!(resumed.prompt.contains("### Run 1, building: stopped by the office"));
    office.work_until(|office| office.has_passed(second)).await;
    assert!(office.has_passed(first));
}

#[tokio::test(flavor = "multi_thread")]
async fn saves_what_a_killed_office_left_behind() {
    let gate = Arc::new(Semaphore::new(0));
    let mut office = WorkOffice::start(slow_builder(&gate));
    let feature = office.ask_for("add a wish list");
    office.work_until(is_building).await;

    office.restart().await;

    let task = office.task("Keep the list");
    assert_eq!(task.state, TaskState::Interrupted);
    assert_eq!(git(&task.clone.unwrap(), &["show", "HEAD:half.txt"]), "half of it");
    gate.add_permits(10);
    office.work_until(|office| office.has_passed(feature)).await;
}
