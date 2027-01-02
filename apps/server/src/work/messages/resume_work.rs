use super::describe_limit::describe_limit;
use super::describe_unknown::describe_unknown;
use super::describe_wait::describe_wait;
use super::resume_project::resume_project;
use super::work_target::WorkTarget;
use crate::work::flow::work_tools::WorkTools;
use crate::work::owner::feature_topic::feature_topic;
use crate::work::service::constants::PAUSED;
use crate::work::service::work_service::WorkService;
use crate::work::tasks::feature_state::FeatureState;
use crate::work::tasks::task_kind::TaskKind;
use crate::work::tasks::task_state::TaskState;
use crate::work::tasks::work_task::WorkTask;

/// Goes on with the whole office, a project, or a parked feature, whose tasks get all their tries again.
pub fn resume_work(work: &WorkService, target: WorkTarget) -> rusqlite::Result<String> {
    let tools = &work.tools;
    let id = match target {
        WorkTarget::Office => return resume_office(work),
        WorkTarget::Project(project) => return resume_project(work, &project),
        WorkTarget::Feature(id) => id,
    };
    let Some(feature) = tools.store.feature(id)? else {
        return Ok(describe_unknown(id));
    };
    if feature.state != FeatureState::Parked {
        return Ok(format!(
            "“{}” isn't on hold, so there's nothing to resume.",
            feature.title
        ));
    }
    free_tasks(tools, id)?;
    tools.store.forget_note(&feature_topic(id))?;
    tools.store.change_feature(id, |feature| {
        feature.state = FeatureState::Queued;
        feature.reason = None;
    })?;
    work.wake.notify_one();

    Ok(format!(
        "“{}” is back in the queue.{}",
        feature.title,
        describe_wait(work, &feature.project)?
    ))
}

/// A project the owner held by itself stays on hold.
fn resume_office(work: &WorkService) -> rusqlite::Result<String> {
    work.tools.store.set_value(PAUSED, &false)?;
    work.wake.notify_one();
    let on_hold = work.project_queues()?.paused;
    let rest = match on_hold.first() {
        Some(project) => format!(
            " Still on hold: {}. Say “{project}: resume” to go on there too.",
            on_hold.join(", ")
        ),
        None => String::new(),
    };

    Ok(format!("We're back on it.{}{rest}", describe_limit(work)))
}

fn free_tasks(tools: &WorkTools, feature_id: i64) -> rusqlite::Result<()> {
    let mut tasks = tools.store.tasks()?;
    tasks.retain(|task| task.feature_id == feature_id);
    let is_all_done = tasks.iter().all(|task| task.state == TaskState::Done);
    for task in &tasks {
        let is_test_to_repeat = is_all_done && task.kind == TaskKind::Test;
        if let Some(question_id) = task.waits_for_question {
            tools
                .talk
                .store
                .change_question(question_id, |question| question.silent_for = 0)?;
        }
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
    task.long_runs = 0;
    task.state = TaskState::Waiting;
    task.failures = 0;
    task.had_last_try = false;
    task.office_failures = 0;
    task.test_rounds = 0;
    task.waits_until = None;
    task.waits_for_question = None;
    task.reason = None;
}
