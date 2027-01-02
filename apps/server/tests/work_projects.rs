mod support;

use std::sync::Arc;

use agent_office::work::controller::work_overview::WorkOverview;
use agent_office::work::projects::project_state::ProjectState;
use agent_office::work::tasks::feature_state::FeatureState;
use futures_util::FutureExt;
use serde_json::json;
use tokio::sync::{Barrier, Semaphore};

use support::play_good_agent::play_good_agent;
use support::scripted_claude::Script;
use support::work_office::{SHOP_AND_BLOG, WorkOffice};

fn good_agents() -> Script {
    Arc::new(|turn| play_good_agent(turn).boxed())
}

/// Which project each turn of a step was in, oldest first.
fn projects_of(office: &WorkOffice) -> Vec<&'static str> {
    office
        .claude
        .turns()
        .iter()
        .filter(|turn| turn.step() != "reply")
        .map(|turn| if turn.is_in("blog") { "blog" } else { "shop" })
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn two_projects_are_built_at_the_same_time() {
    let both_build = Arc::new(Barrier::new(2));
    let office = WorkOffice::start_with(
        SHOP_AND_BLOG,
        Arc::new(move |turn| {
            let both_build = both_build.clone();
            async move {
                if turn.step() == "build" {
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

    let builds: Vec<bool> = office
        .claude
        .turns()
        .iter()
        .filter(|turn| turn.step() == "build")
        .map(|turn| turn.is_in("blog"))
        .collect();
    assert_eq!(builds.len(), 2);
    assert_ne!(builds[0], builds[1]);
    let projects = WorkOverview::read(&office.state.work).unwrap().projects;
    assert_eq!(
        projects.iter().map(|project| &project.name).collect::<Vec<_>>(),
        ["shop", "blog"]
    );
    let shares: Vec<f64> = projects.iter().map(|project| project.usage_share.unwrap()).collect();
    assert!(shares.iter().all(|share| *share > 0.0), "{shares:?}");
    assert!((shares.iter().sum::<f64>() - 100.0).abs() < 0.001, "{shares:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_project_that_fails_never_stops_the_other() {
    let office = WorkOffice::start_with(SHOP_AND_BLOG, good_agents());
    std::fs::remove_dir_all(office.root().join("blog.git")).unwrap();
    let blog = office.ask_in("blog", "add a search");
    let shop = office.ask_in("shop", "add a wish list");

    office.work_until(|office| office.has_passed(shop)).await;

    assert!(!office.has_passed(blog));
    assert!(projects_of(&office).iter().all(|project| *project == "shop"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_project_on_hold_saves_its_work_while_the_other_goes_on() {
    let gate = Arc::new(Semaphore::new(0));
    let held = gate.clone();
    let office = WorkOffice::start_with(
        SHOP_AND_BLOG,
        Arc::new(move |turn| {
            let held = held.clone();
            async move {
                if turn.step() == "build" && turn.is_in("blog") {
                    turn.write("half.txt", "half of it\n");
                    held.acquire().await.unwrap().forget();
                }
                play_good_agent(turn).await
            }
            .boxed()
        }),
    );
    office.say("blog: add a search").await;
    office
        .work_until(|office| office.claude.steps().contains(&"build"))
        .await;

    let said = office.say("pause blog").await;
    assert!(said.starts_with("blog is on hold."), "{said}");
    assert_eq!(office.say("blog: pause").await, "blog is on hold already.");
    office
        .work_until(|office| office.state.work.running_count() == 0 && office.claude.steps().contains(&"save"))
        .await;
    let states: Vec<ProjectState> = WorkOverview::read(&office.state.work)
        .unwrap()
        .projects
        .iter()
        .map(|project| project.state)
        .collect();
    assert_eq!(states, [ProjectState::Idle, ProjectState::Paused]);
    let turns_before = projects_of(&office)
        .iter()
        .filter(|project| **project == "blog")
        .count();

    let queued = office.say("blog: add tags").await;
    assert!(queued.contains("blog is on hold"), "{queued}");
    office.say("shop: add a wish list").await;
    office.work_until(|office| office.has_passed(3)).await;
    assert_eq!(
        projects_of(&office)
            .iter()
            .filter(|project| **project == "blog")
            .count(),
        turns_before
    );
    assert_eq!(office.feature(2).state, FeatureState::Queued);
    let status = office.say("status").await;
    assert!(status.contains("blog (on hold):"), "{status}");

    office.say("pause").await;
    let resumed = office.say("resume").await;
    assert!(resumed.contains("Still on hold: blog."), "{resumed}");

    gate.add_permits(10);
    assert_eq!(office.say("blog: resume").await, "We're back on blog.");
    office.work_until(|office| office.has_passed(1)).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn one_place_goes_around_and_the_owners_choice_comes_first() {
    let one_place = SHOP_AND_BLOG.replace("work:\n", "work:\n  parallel-agents: 1\n");
    let office = WorkOffice::start_with(&one_place, good_agents());
    office.say("shop: add a wish list").await;
    office.say("blog: add a search").await;
    let said = office.say("prioritize blog").await;
    assert!(said.starts_with("Done. blog goes first now"), "{said}");
    let status = office.say("status").await;
    assert!(status.contains("blog (goes first):"), "{status}");

    office
        .work_until(|office| office.has_passed(1) && office.has_passed(2))
        .await;

    let order = projects_of(&office);
    assert_eq!(order[..4], ["blog", "shop", "blog", "shop"], "{order:?}");
    let usual = office.say("blog: normal priority").await;
    assert!(usual.contains("waits its turn"), "{usual}");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_coordinator_holds_a_project_it_knows() {
    for (project, answer) in [("blog", "blog is on hold."), ("bank", "bank")] {
        let office = WorkOffice::start_with(
            SHOP_AND_BLOG,
            Arc::new(move |turn| {
                async move {
                    if !turn.is_for_the_coordinator() {
                        return None;
                    }
                    let change = json!({ "change": "pause", "project": project });

                    Some(json!(turn.use_work_tool("change_work", change).await))
                }
                .boxed()
            }),
        );

        let said = office.say("could you give that one a rest for a while").await;

        assert!(said.contains(answer), "{said}");
        assert_eq!(
            office.state.work.project_queues().unwrap().is_paused(project),
            project == "blog"
        );
    }
}
