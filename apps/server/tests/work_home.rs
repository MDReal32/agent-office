mod support;

use std::sync::Arc;

use agent_office::brief::constants::COMPANY_BRIEF_FILE;
use agent_office::events::office_event::OfficeEvent;
use futures_util::FutureExt;
use serde_json::json;

use support::play_good_agent::play_good_agent;
use support::scripted_turn::ScriptedTurn;
use support::work_office::WorkOffice;

const QUESTION: &str = "How are pages cached?";

/// A plan like the good agent's, whose task goes to `role`.
async fn plan_for(turn: ScriptedTurn, role: &str) -> Option<serde_json::Value> {
    let mut answer = play_good_agent(turn).await?;
    answer["report"]["tasks"][0]["agent"] = json!(role);

    Some(answer)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_repositorys_own_coordinator_plans_and_gives_the_task_to_one_of_its_roles() {
    let office = WorkOffice::start_home(Arc::new(|turn| {
        async move {
            match turn.step() {
                "plan" if turn.is_in("blog") => plan_for(turn, "web").await,
                _ => play_good_agent(turn).await,
            }
        }
        .boxed()
    }));
    let mut events = office.state.events.subscribe().receiver;
    let (blog, shop) = (
        office.ask_in("blog", "add a search"),
        office.ask_in("shop", "add a wish list"),
    );

    office
        .work_until(|office| office.has_passed(blog) && office.has_passed(shop))
        .await;

    let turns = office.claude.turns();
    let turn_of = |step: &str, project: &str| {
        turns
            .iter()
            .find(|turn| turn.step() == step && turn.is_in(project))
            .unwrap()
    };
    let plan = turn_of("plan", "blog");
    assert!(plan.options.append_system_prompt.contains("The blog comes first."));
    assert_eq!(plan.options.model.as_deref(), Some("haiku"));
    assert!(plan.prompt.contains("- `web`: Does web work."));
    assert!(!plan.prompt.contains("- `coordinator`"));
    let build = turn_of("build", "blog");
    assert!(build.options.append_system_prompt.contains("You build pages."));
    assert_eq!(build.options.model.as_deref(), Some("haiku"));
    let at_work = std::iter::from_fn(|| events.try_recv().ok())
        .any(|event| matches!(event, OfficeEvent::WorkStarted { actor_id, .. } if actor_id == "blog:web"));
    assert!(at_work, "the builder isn't drawn at their own desk");

    let plan = turn_of("plan", "shop");
    assert!(!plan.prompt.contains("The roles you give the tasks to"));
    assert!(!plan.options.append_system_prompt.contains("The blog comes first."));
    assert_eq!(turn_of("build", "shop").options.model.as_deref(), Some("sonnet"));
    let desks: Vec<String> = office.thread(blog).into_iter().map(|(_, text)| text).collect();
    assert!(
        desks.iter().any(|text| text.contains("Keep the list (web)")),
        "{desks:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_master_coordinator_asks_a_repositorys_coordinator_and_tells_the_owner() {
    let office = WorkOffice::start_home(Arc::new(|turn: ScriptedTurn| {
        async move {
            if turn.is_for_the_coordinator() {
                let asked = json!({ "repository": "blog", "text": QUESTION });
                return Some(json!(turn.use_work_tool("ask_coordinator", asked).await));
            }

            turn.prompt.contains(QUESTION).then(|| json!("For an hour."))
        }
        .boxed()
    }));

    let answer = office.say("how long does the blog keep pages?").await;

    assert!(answer.contains("For an hour."), "{answer}");
    let turns = office.claude.turns();
    let master = turns.iter().find(|turn| turn.is_for_the_coordinator()).unwrap();
    assert!(master.folder.ends_with("home"));
    assert!(
        master
            .options
            .append_system_prompt
            .contains("You are the master coordinator")
    );
    let asked = turns.iter().find(|turn| turn.prompt.contains(QUESTION)).unwrap();
    assert!(asked.folder.ends_with("home/repos/blog"));
    assert_eq!(
        asked.options.mcp_servers,
        ["log"],
        "the office's own tools are the master's"
    );
    assert!(asked.options.append_system_prompt.contains("The blog comes first."));
    let denied = asked.options.settings.as_ref().unwrap()["permissions"]["deny"].to_string();
    assert!(
        denied.contains("home/repos/shop/**") && denied.contains("home/.state/**"),
        "{denied}"
    );
    assert!(!denied.contains("repos/blog"), "{denied}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_repository_is_planned_with_its_own_brief_and_never_with_another_ones() {
    let office = WorkOffice::start_home(Arc::new(|turn| play_good_agent(turn).boxed()));
    let home = office.state.work.tools.workspace_root.clone();
    for (folder, text) in [
        (home.to_path_buf(), "The home sells all."),
        (home.join("repos/shop"), "The shop sells tea."),
    ] {
        let file = folder.join(COMPANY_BRIEF_FILE);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    let (blog, shop) = (
        office.ask_in("blog", "add a search"),
        office.ask_in("shop", "add a wish list"),
    );

    office
        .work_until(|office| office.has_passed(blog) && office.has_passed(shop))
        .await;

    let turns = office.claude.turns();
    let plan_of = |project: &str| {
        turns
            .iter()
            .find(|turn| turn.step() == "plan" && turn.is_in(project))
            .unwrap()
    };
    assert!(plan_of("shop").prompt.contains("The shop sells tea."));
    for other in ["The shop sells tea.", "The home sells all."] {
        assert!(!plan_of("blog").prompt.contains(other), "{other}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_coordinator_of_a_homes_only_repository_talks_with_the_owner_itself() {
    let office = WorkOffice::start_home_of(
        &["blog"],
        Arc::new(|turn: ScriptedTurn| {
            async move {
                if turn.is_for_the_coordinator() {
                    return Some(json!("Hi."));
                }
                play_good_agent(turn).await
            }
            .boxed()
        }),
    );
    let feature = office.ask_in("blog", "add a search");

    office.say("hello").await;
    office.work_until(|office| office.has_passed(feature)).await;

    let turns = office.claude.turns();
    let coordinator = turns.iter().find(|turn| turn.is_for_the_coordinator()).unwrap();
    assert!(coordinator.folder.ends_with("home/repos/blog"));
    assert_eq!(coordinator.options.model.as_deref(), Some("haiku"));
    let instructions = &coordinator.options.append_system_prompt;
    assert!(instructions.contains("The blog comes first."));
    assert!(instructions.contains("its master coordinator's job is yours too"));
    assert!(!instructions.contains("You are the master coordinator"));
    assert!(
        !coordinator
            .options
            .allowed_tools
            .contains(&"mcp__work__ask_coordinator".to_owned())
    );

    let plan = office.state.floor_plan.current();
    let desk = plan.occupants.iter().find(|desk| desk.id == plan.coordinator).unwrap();
    assert_eq!(desk.person.as_ref().unwrap().name, "Aysel");
    assert!(!plan.occupants.iter().any(|desk| desk.id == "blog-coordinator"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_single_repository_has_no_master_coordinator() {
    let office = WorkOffice::start(Arc::new(|turn: ScriptedTurn| {
        async move { turn.is_for_the_coordinator().then(|| json!("Hi.")) }.boxed()
    }));

    office.say("hello").await;

    let turns = office.claude.turns();
    let coordinator = turns.iter().find(|turn| turn.is_for_the_coordinator()).unwrap();
    assert!(!coordinator.options.append_system_prompt.contains("master coordinator"));
    assert!(
        !coordinator
            .options
            .allowed_tools
            .contains(&"mcp__work__ask_coordinator".to_owned())
    );
}
