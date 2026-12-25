use crate::work::flow::work_tools::WorkTools;
use crate::work::service::constants::PAUSED;
use crate::work::service::work_service::WorkService;
use crate::work::tasks::feature_state::FeatureState;
use crate::work::tasks::task_kind::TaskKind;
use crate::work::tasks::task_state::TaskState;
use crate::work::tasks::work_task::WorkTask;

/// Goes on with the whole office, or with a parked feature, whose tasks get all their tries again.
pub fn resume_work(work: &WorkService, id: Option<i64>) -> rusqlite::Result<String> {
    let tools = &work.tools;
    let Some(id) = id else {
        tools.store.set_value(PAUSED, &false)?;
        work.wake.notify_one();
        return Ok(format!("Going on.{}", describe_wait(work)?));
    };
    let Some(feature) = tools.store.feature(id)? else {
        return Ok(format!("There is no #{id}."));
    };
    if feature.state != FeatureState::Parked {
        return Ok(format!(
            "#{id} {} isn't parked, so there is nothing to resume.",
            feature.title
        ));
    }
    free_tasks(tools, id)?;
    tools.store.change_feature(id, |feature| {
        feature.state = FeatureState::Queued;
        feature.reason = None;
    })?;
    work.wake.notify_one();

    Ok(format!(
        "Going on with #{id} {}.{}",
        feature.title,
        describe_wait(work)?
    ))
}

fn free_tasks(tools: &WorkTools, feature_id: i64) -> rusqlite::Result<()> {
    let mut tasks = tools.store.tasks()?;
    tasks.retain(|task| task.feature_id == feature_id);
    let is_all_done = tasks.iter().all(|task| task.state == TaskState::Done);
    for task in &tasks {
        let is_test_to_repeat = is_all_done && task.kind == TaskKind::Test;
        tools.store.change_task(task.id, |task| {
            if is_test_to_repeat {
                task.start_testing_anew();
                task.state = TaskState::Waiting;
            }
            if task.state == TaskState::Parked {
                give_new_tries(task);
            }
        })?;
    }

    Ok(())
}

fn give_new_tries(task: &mut WorkTask) {
    task.state = TaskState::Waiting;
    task.failures = 0;
    task.had_last_try = false;
    task.office_failures = 0;
    task.test_rounds = 0;
    task.waits_until = None;
    task.reason = None;
}

fn describe_wait(work: &WorkService) -> rusqlite::Result<&'static str> {
    if work.is_paused()? {
        return Ok(" The office itself is still paused; say “resume” to go on.");
    }
    if work.tools.usage.allowance().is_limited() {
        return Ok(" Nothing new starts before the plan's limits allow, and then it does by itself.");
    }

    Ok("")
}
