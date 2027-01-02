mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use agent_office::work::handoffs::handoff_ending::HandoffEnding;
use agent_office::work::talk::speaker::Speaker;
use futures_util::FutureExt;
use serde_json::{Value, json};

use support::play_good_agent::play_good_agent;
use support::scripted_claude::Script;
use support::scripted_turn::ScriptedTurn;
use support::work_office::{SHOP, WorkOffice};

/// Good agents whose builder hands over `runs` times before it is done, and `summary` for whoever sums
/// that up.
fn builder_of_many_runs(runs: usize, summary: Value) -> Script {
    let built = Arc::new(AtomicUsize::new(0));

    Arc::new(move |turn| {
        let run = if turn.step() == "build" {
            built.fetch_add(1, Ordering::Relaxed) + 1
        } else {
            0
        };
        let summary = summary.clone();
        async move {
            match turn.step() {
                "summary" => Some(summary),
                "build" if run <= runs => {
                    turn.write(&format!("part-{run}.txt"), "a part\n");
                    Some(json!({
                        "outcome": "saved",
                        "note": {
                            "done": format!("part {run}"),
                            "next": format!("part {}", run + 1),
                            "failed_attempts": if run == 3 { "Caching the list: it went stale." } else { "None." },
                        },
                        "report": {},
                    }))
                }
                _ => play_good_agent(turn).await,
            }
        }
        .boxed()
    })
}

fn turns_of(office: &WorkOffice, step: &str) -> Vec<ScriptedTurn> {
    let mut turns = office.claude.turns();
    turns.retain(|turn| turn.step() == step);

    turns
}

#[tokio::test(flavor = "multi_thread")]
async fn sums_ten_handoffs_up_and_goes_on_from_the_summary() {
    let summary = json!({
        "done": "Parts 1 to 10.",
        "decisions": [],
        "failed_attempts": [{ "attempt": "Caching the list", "why_it_failed": "it went stale" }],
        "still_open": "Part 11.",
    });
    let office = WorkOffice::start(builder_of_many_runs(11, summary));
    let id = office.ask_for("add a wish list");

    office.work_until(|office| office.has_passed(id)).await;

    let builds = turns_of(&office, "build");
    assert_eq!(builds.len(), 12);
    assert!(builds.iter().all(|turn| turn.options.resume.is_none()));
    let tenth = &builds[9].prompt;
    assert!(
        tenth.contains("### Run 1, building") && tenth.contains("### Run 9, building"),
        "{tenth}"
    );

    let summaries = turns_of(&office, "summary");
    assert_eq!(summaries.len(), 1);
    assert_eq!(summaries[0].options.tools, Some(Vec::new()), "it may touch nothing");
    assert!(summaries[0].options.is_one_off);
    assert!(summaries[0].prompt.contains("Caching the list: it went stale."));

    let eleventh = &builds[10].prompt;
    assert!(eleventh.contains("### Runs 1 to 10, summed up"), "{eleventh}");
    assert!(eleventh.contains("- Caching the list: it went stale"), "{eleventh}");
    assert!(eleventh.contains("git is right"), "{eleventh}");
    assert!(!eleventh.contains("### Run 1, building"), "{eleventh}");
    let twelfth = &builds[11].prompt;
    let (sum, last) = (twelfth.find("### Runs 1 to 10"), twelfth.find("### Run 11, building"));
    assert!(sum.is_some() && sum < last, "{twelfth}");

    let task = office.task("Keep the list");
    assert_eq!(
        office.handoffs(&task, Speaker::Builder).len(),
        12,
        "the originals are kept"
    );
    let everything = builds[11].use_thread_tool("read_handoffs", json!({})).await;
    assert!(everything.contains("### Run 1, building"), "{everything}");
}

#[tokio::test(flavor = "multi_thread")]
async fn takes_no_summary_that_leaves_out_what_failed() {
    let summary = json!({ "done": "All fine.", "decisions": [], "failed_attempts": [], "still_open": "" });
    let office = WorkOffice::start(builder_of_many_runs(10, summary));
    let id = office.ask_for("add a wish list");

    office.work_until(|office| office.has_passed(id)).await;

    let eleventh = &turns_of(&office, "build")[10].prompt;
    assert!(!eleventh.contains("summed up"), "{eleventh}");
    assert!(eleventh.contains("### Run 1, building"), "{eleventh}");
    assert!(eleventh.contains("### Run 10, building"), "{eleventh}");
}

#[tokio::test(flavor = "multi_thread")]
async fn keeps_the_builders_words_from_whoever_judges_its_work() {
    let office = WorkOffice::start(builder_of_many_runs(2, json!({})));
    let id = office.ask_for("add a wish list");

    office.work_until(|office| office.has_passed(id)).await;

    for step in ["review", "test"] {
        for turn in turns_of(&office, step) {
            assert!(!turn.prompt.contains("Done: part"), "{}", turn.prompt);
        }
    }
    let task = office.task("Keep the list");
    let left = office.handoffs(&task, Speaker::Reviewer);
    assert_eq!((left.len(), left[0].ending), (1, HandoffEnding::Finished));
    assert_eq!(left[0].note.done, "It does what the task says.");
}

#[tokio::test(flavor = "multi_thread")]
async fn hands_over_when_a_run_was_long_enough() {
    let builds = Arc::new(AtomicUsize::new(0));
    let short = SHOP.replace("work:\n", "work:\n  run-minutes: 0\n");
    let office = WorkOffice::start_with(
        &short,
        Arc::new(move |turn| {
            let is_first = turn.step() == "build" && builds.fetch_add(1, Ordering::Relaxed) == 0;
            async move {
                if is_first {
                    return None;
                }
                play_good_agent(turn).await
            }
            .boxed()
        }),
    );
    let id = office.ask_for("add a wish list");

    office.work_until(|office| office.has_passed(id)).await;

    let left = office.handoffs(&office.task("Keep the list"), Speaker::Builder);
    assert_eq!(left[0].ending, HandoffEnding::TimeUp);
    assert_eq!(left[0].note.done, "half of it");
    assert!(turns_of(&office, "build")[1].prompt.contains("its time was up"));
}
