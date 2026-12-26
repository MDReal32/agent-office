use std::path::Path;
use std::sync::Arc;

use serde_json::{Value, json};
use tokio::sync::watch;

use super::add_merge_task::add_merge_task;
use super::close_left_question::close_left_question;
use super::constants::ALPHA_POLL;
use super::find_awaited_question::find_awaited_question;
use super::find_test_phase::find_first_test_phase;
use super::hand_to_alpha::hand_to_alpha;
use super::interrupt_step::interrupt_step;
use super::is_learned::is_learned;
use super::open_step_clone::open_step_clone;
use super::prepare_step::prepare_step;
use super::settle_build::settle_build;
use super::settle_learning::settle_learning;
use super::settle_plan::settle_plan;
use super::settle_review::settle_review;
use super::settle_test::settle_test;
use super::step_error::StepError;
use super::step_scope::StepScope;
use super::work_tools::WorkTools;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::steps::step_ending::StepEnding;
use crate::work::steps::step_order::StepOrder;
use crate::work::steps::stop_leftover_programs::stop_leftover_programs;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::task_phase::TaskPhase;
use crate::work::tasks::task_state::TaskState;
use crate::work::tasks::work_task::WorkTask;

/// Does a task's next step: prepares its folder and session, runs the agent, and acts on its answer. An
/// answer the office already has, from before it was stopped, isn't asked for again.
pub async fn take_step(
    tools: &Arc<WorkTools>,
    task_id: i64,
    orders: watch::Receiver<StepOrder>,
) -> Result<(), StepError> {
    let Some(mut task) = tools.store.task(task_id)? else {
        return Ok(());
    };
    let Some(feature) = tools.store.feature(task.feature_id)? else {
        return Ok(());
    };
    let Some(repository) = tools.repositories.get(&task.project) else {
        return Err(StepError::Blocked(format!(
            "office.yml doesn't name the project {} any more",
            task.project
        )));
    };
    let conflicts = repository.refresh().await?;
    if let (Some(report), Some(clone)) = (&task.report, &task.clone)
        && clone.join(".git").exists()
    {
        return settle(tools, repository, &feature, &task, clone, report).await;
    }
    if !is_ready(tools, repository, &mut task, !conflicts.is_empty()).await? {
        return Ok(());
    }

    let clone = open_step_clone(repository, &mut task).await?;
    let kept = task.clone();
    let is_wanted = tools.change_running(task_id, |task| {
        task.phase = kept.phase;
        task.clone = kept.clone;
        task.branch = kept.branch;
        task.commit = kept.commit;
    })?;
    if !is_wanted {
        return Ok(repository.remove_clone(&clone)?);
    }
    let started_at = tools.clock.now();
    let run = prepare_step(tools, repository, &feature, &task, &clone, &conflicts)?;
    let host = run.host.clone();
    let ending = tools
        .driver
        .run(run, orders, |session_id| {
            let kept = tools.change_running(task_id, |task| task.session_id = Some(session_id.to_owned()));
            if let Err(error) = kept {
                tracing::error!(%error, "a step's session can't be kept");
            }
        })
        .await;
    stop_leftover_programs(&clone).await;

    match ending {
        StepEnding::Finished(mut report) => {
            close_left_question(tools, &task)?;
            if let Some(fields) = report.as_object_mut() {
                fields.insert("used_the_app".to_owned(), json!(host.has_used_the_app()));
            }
            let is_wanted = tools.change_running(task_id, |task| {
                task.report = Some(report.clone());
                task.office_failures = 0;
            })?;
            match tools.store.task(task_id)? {
                Some(task) if is_wanted => settle(tools, repository, &feature, &task, &clone, &report).await,
                _ => Ok(()),
            }
        }
        StepEnding::Saved(note) => interrupt_step(tools, repository, &task, Some(&clone), note, None).await,
        StepEnding::LimitReached => interrupt_step(tools, repository, &task, Some(&clone), None, None).await,
        StepEnding::Waiting(note) => {
            let question = find_awaited_question(tools, task_id, started_at)?;
            interrupt_step(tools, repository, &task, Some(&clone), Some(note), Some(question)).await
        }
        StepEnding::Failed(reason) => Err(StepError::Agent(vec![reason])),
        StepEnding::Unavailable(reason) => Err(StepError::Unavailable(reason)),
    }
}

/// Skips what a project doesn't need, and answers whether an agent can start: a test waits for the
/// owner's changes to be settled and for alpha to run the commit.
async fn is_ready(
    tools: &WorkTools,
    repository: &ProjectRepository,
    task: &mut WorkTask,
    has_conflicts: bool,
) -> Result<bool, StepError> {
    if task.phase == TaskPhase::Learn && is_learned(repository) {
        task.phase = TaskPhase::Plan;
    }
    if !task.phase.is_test() || task.session_id.is_some() {
        return Ok(true);
    }
    if has_conflicts {
        add_merge_task(tools, task)?;
        return Ok(false);
    }
    if task.phase == TaskPhase::TestLocally && repository.config.app.is_none() {
        task.phase = find_first_test_phase(&repository.config).ok_or_else(|| {
            StepError::Blocked(
                "office.yml says neither how to start the project's app nor where its alpha is, so nobody can test it"
                    .to_owned(),
            )
        })?;
    }
    let Some(alpha) = repository
        .config
        .alpha
        .as_ref()
        .filter(|_| task.phase == TaskPhase::TestAlpha)
    else {
        return Ok(true);
    };
    if hand_to_alpha(tools, repository, alpha, task).await? {
        return Ok(true);
    }
    let waits_until = tools.clock.now() + ALPHA_POLL;
    tools.change_running(task.id, |task| {
        task.phase = TaskPhase::TestAlpha;
        task.state = TaskState::Waiting;
        task.waits_until = Some(waits_until);
    })?;

    Ok(false)
}

async fn settle(
    tools: &WorkTools,
    repository: &ProjectRepository,
    feature: &Feature,
    task: &WorkTask,
    clone: &Path,
    report: &Value,
) -> Result<(), StepError> {
    let step = StepScope {
        tools,
        repository,
        feature,
        task,
        clone,
        report,
    };
    match task.phase {
        TaskPhase::Learn => settle_learning(&step).await,
        TaskPhase::Plan => settle_plan(&step).await,
        TaskPhase::Build | TaskPhase::Fix => settle_build(&step).await,
        TaskPhase::Review => settle_review(&step).await,
        TaskPhase::TestLocally | TaskPhase::TestAlpha | TaskPhase::TestMobile => settle_test(&step).await,
    }
}
