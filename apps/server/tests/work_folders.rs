mod support;

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use futures_util::FutureExt;
use serde_json::{Value, json};
use tokio::sync::Barrier;

use support::play_good_agent::play_good_agent;
use support::scripted_claude::Script;
use support::scripted_turn::ScriptedTurn;
use support::work_office::{SHOP, SHOP_AND_BLOG, WorkOffice};

const INTEGRATION: &str = "agent-office/integration";

fn with_worktrees(mode: &str) -> String {
    SHOP.replace("work:\n", &format!("work:\n  worktrees: {mode}\n"))
}

/// Good agents whose plan has two tasks that don't depend on each other.
async fn play_two_tasks(turn: ScriptedTurn) -> Option<Value> {
    let is_plan = turn.step() == "plan";
    let mut answer = play_good_agent(turn).await?;
    if is_plan {
        let mut other = answer["report"]["tasks"][0].clone();
        other["title"] = json!("Show the list");
        answer["report"]["tasks"].as_array_mut().unwrap().push(other);
    }

    Some(answer)
}

/// Agents that build two tasks only when both are at it at once.
fn two_at_once() -> Script {
    let both_build = Arc::new(Barrier::new(2));

    Arc::new(move |turn| {
        let both_build = both_build.clone();
        async move {
            if turn.step() == "build" {
                both_build.wait().await;
            }
            play_two_tasks(turn).await
        }
        .boxed()
    })
}

fn builds(office: &WorkOffice) -> Vec<ScriptedTurn> {
    let mut turns = office.claude.turns();
    turns.retain(|turn| turn.step() == "build");

    turns
}

/// The names of the folders the two tasks were built in, and that both tasks were merged.
fn folders_of_two_builds(office: &WorkOffice) -> Vec<String> {
    let builds = builds(office);
    assert_eq!(builds.len(), 2);
    let files = office.remote(&["ls-tree", "-r", "--name-only", INTEGRATION]);
    for turn in &builds {
        assert!(files.contains(&format!("wishes-{}.txt", turn.session_id)), "{files}");
    }
    let mut names: Vec<String> = builds
        .iter()
        .map(|turn| turn.folder.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    names.sort();

    names
}

#[tokio::test(flavor = "multi_thread")]
async fn gives_a_second_task_a_folder_of_its_own_only_while_the_first_works() {
    let office = WorkOffice::start_with(&with_worktrees("auto"), two_at_once());
    let id = office.ask_for("add a wish list");

    office.work_until(|office| office.has_passed(id)).await;

    let names = folders_of_two_builds(&office);
    assert_eq!(names[1], "shared", "{names:?}");
    assert!(names[0].ends_with("-build"), "{names:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn gives_every_task_a_folder_of_its_own_and_removes_it_after_the_merge() {
    let office = WorkOffice::start_with(&with_worktrees("on"), two_at_once());
    let id = office.ask_for("add a wish list");

    office.work_until(|office| office.has_passed(id)).await;

    let names = folders_of_two_builds(&office);
    assert!(names.iter().all(|name| name.ends_with("-build")), "{names:?}");
    assert!(builds(&office).iter().all(|turn| !turn.folder.exists()));
}

#[tokio::test(flavor = "multi_thread")]
async fn works_on_one_task_after_the_other_without_worktrees() {
    let (now, most) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let seen = most.clone();
    let office = WorkOffice::start_with(
        &with_worktrees("off"),
        Arc::new(move |turn| {
            let (now, most) = (now.clone(), most.clone());
            async move {
                most.fetch_max(now.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
                tokio::time::sleep(Duration::from_millis(50)).await;
                now.fetch_sub(1, Ordering::SeqCst);
                play_two_tasks(turn).await
            }
            .boxed()
        }),
    );
    let id = office.ask_for("add a wish list");

    office.work_until(|office| office.has_passed(id)).await;

    assert_eq!(folders_of_two_builds(&office), ["shared", "shared"]);
    assert_eq!(seen.load(Ordering::SeqCst), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn goes_on_with_work_whose_folder_another_task_took_meanwhile() {
    let runs = Arc::new(AtomicUsize::new(0));
    let office = WorkOffice::start_with(
        &with_worktrees("off"),
        Arc::new(move |turn| {
            let run = if turn.place == "2-build" {
                runs.fetch_add(1, Ordering::Relaxed) + 1
            } else {
                0
            };
            async move {
                if run == 1 {
                    turn.write("half.txt", "half of it\n");
                    return Some(json!({
                        "outcome": "stuck",
                        "note": { "done": "half", "next": "the rest", "failed_attempts": "None." },
                        "report": {},
                    }));
                }
                if run == 2 {
                    assert!(turn.folder.join("half.txt").exists(), "the work is lost");
                }
                play_two_tasks(turn).await
            }
            .boxed()
        }),
    );
    let id = office.ask_for("add a wish list");

    office.work_until(|office| office.has_passed(id)).await;

    let files = office.remote(&["ls-tree", "-r", "--name-only", INTEGRATION]);
    assert!(files.contains("half.txt"), "{files}");
}

#[tokio::test(flavor = "multi_thread")]
async fn gives_each_agent_ports_of_its_own_and_hides_the_other_project() {
    let both_build = Arc::new(Barrier::new(2));
    let config = SHOP_AND_BLOG
        .replace("localhost:4000", "localhost:{port}")
        .replace("localhost:4001", "localhost:{port}");
    let office = WorkOffice::start_with(
        &config,
        Arc::new(move |turn| {
            let both_build = both_build.clone();
            async move {
                if turn.step() == "build" {
                    let other = if turn.is_in("blog") {
                        "../../../shop"
                    } else {
                        "../../../blog"
                    };
                    let file = turn.folder.join(other).join("hub/README.md");
                    assert!(!turn.may_use("Write", json!({ "file_path": file, "content": "" })).await);
                    assert!(!turn.may_use("Read", json!({ "file_path": file })).await);
                    both_build.wait().await;
                }
                play_good_agent(turn).await
            }
            .boxed()
        }),
    );
    let (shop, blog) = (
        office.ask_in("shop", "add a wish list"),
        office.ask_in("blog", "add a search"),
    );

    office
        .work_until(|office| office.has_passed(shop) && office.has_passed(blog))
        .await;

    let builds = builds(&office);
    let ports: BTreeSet<&str> = builds
        .iter()
        .map(|turn| {
            let after = turn.prompt.split("http://localhost:").nth(1).unwrap();
            after.split('`').next().unwrap()
        })
        .collect();
    assert_eq!(ports.len(), 2, "{ports:?}");
    for turn in &builds {
        let work = turn.folder.ancestors().nth(3).unwrap();
        let other = work.join(if turn.is_in("blog") { "shop" } else { "blog" });
        for denied in ["denyRead", "denyWrite"] {
            let paths = &turn.options.settings.as_ref().unwrap()["sandbox"]["filesystem"][denied];
            let paths: Vec<&Path> = paths
                .as_array()
                .unwrap()
                .iter()
                .map(|path| Path::new(path.as_str().unwrap()))
                .collect();
            assert!(paths.contains(&other.as_path()), "{denied}: {paths:?}");
            assert!(
                paths
                    .iter()
                    .any(|path| path.ends_with("blog") && !path.starts_with(work)),
                "{denied}: {paths:?}"
            );
            assert!(
                !paths.iter().any(|path| turn.folder.starts_with(path)),
                "{denied}: {paths:?}"
            );
        }
    }
}
