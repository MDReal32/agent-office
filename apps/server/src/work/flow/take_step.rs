use std::path::Path;
use std::sync::Arc;

use serde_json::{Value, json};
use tokio::sync::watch;

use super::add_merge_task::add_merge_task;
use super::close_left_question::close_left_question;
use super::constants::{ALPHA_POLL, LONG_RUNS_BEFORE_PARKING};
use super::find_awaited_question::find_awaited_question;
use super::find_test_phase::find_first_test_phase;
use super::hand_to_alpha::hand_to_alpha;
use super::interrupt_step::interrupt_step;
use super::interruption::Interruption;
use super::is_learned::is_learned;
use super::name_step_folder::name_step_folder;
use super::open_step_clone::open_step_clone;
use super::prepare_step::prepare_step;
use super::settle_build::settle_build;
use super::settle_learning::settle_learning;
use super::settle_plan::settle_plan;
use super::settle_review::settle_review;
use super::settle_test::settle_test;
use super::step_error::StepError;
use super::step_folder::StepFolder;
use super::step_scope::StepScope;
use super::work_tools::WorkTools;
use crate::work::handoffs::handoff_ending::HandoffEnding;
use crate::work::handoffs::handoff_writer::HandoffWriter;
use crate::work::handoffs::note_handoff::note_handoff;
use crate::work::handoffs::summarize_handoffs::summarize_handoffs;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::steps::step_ending::StepEnding;
use crate::work::steps::step_order::StepOrder;
use crate::work::steps::step_result::StepResult;
use crate::work::steps::stop_leftover_programs::stop_leftover_programs;
use crate::work::steps::summarize_report::summarize_report;
use crate::work::talk::speaker::Speaker;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::step_note::StepNote;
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
    if let Some(report) = task.report.clone()
        && has_folder(repository, &task).await
    {
        let folder = open_step_clone(repository, &mut task).await?;
        return settle(tools, repository, &feature, &task, &folder.clone, &report).await;
    }
    if !is_ready(tools, repository, &mut task, !conflicts.is_empty()).await? {
        return Ok(());
    }

    let StepFolder { clone, hold: _hold } = open_step_clone(repository, &mut task).await?;
    let ports = tools
        .ports
        .reserve()
        .ok_or_else(|| StepError::Unavailable("no port is free on this machine".to_owned()))?;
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
    let writer = HandoffWriter {
        task_id,
        role: Speaker::of(task.phase),
    };
    if let Err(reason) = summarize_handoffs(tools, repository, writer, &task.title, &clone).await {
        tracing::warn!(
            reason,
            "the handoffs of a task couldn't be summed up, so the next run reads them all"
        );
    }
    let started_at = tools.clock.now();
    let run = prepare_step(tools, repository, &feature, &task, &clone, &conflicts, ports.first)?;
    let host = run.host.clone();
    let result = tools
        .driver
        .run(run, orders, |session_id| {
            let kept = tools.change_running(task_id, |task| task.session_id = Some(session_id.to_owned()));
            if let Err(error) = kept {
                tracing::error!(%error, "a step's session can't be kept");
            }
        })
        .await;
    stop_leftover_programs(&clone).await;

    let StepResult {
        ending,
        note,
        has_begun,
        cost_usd,
    } = result;
    tools.note_cost(&task.project, cost_usd);
    let interruption = |ending, waits_for_question| Interruption {
        clone: Some(clone.clone()),
        ending,
        note: note.clone(),
        has_begun,
        waits_for_question,
    };
    match ending {
        StepEnding::Finished(mut report) => {
            let note = note
                .filter(|note| !note.done.trim().is_empty())
                .unwrap_or_else(|| StepNote {
                    done: summarize_report(&report),
                    ..StepNote::default()
                });
            note_handoff(tools, &task, HandoffEnding::Finished, note, None)?;
            close_left_question(tools, &task)?;
            repository
                .keep_work(&name_step_folder(task_id, task.phase), &clone, &task.title)
                .await?;
            if let Some(fields) = report.as_object_mut() {
                fields.insert("used_the_app".to_owned(), json!(host.has_used_the_app()));
                fields.insert("opened_the_app".to_owned(), json!(host.has_opened_the_app()));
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
        StepEnding::Saved | StepEnding::LimitReached => {
            interrupt_step(tools, repository, &task, interruption(HandoffEnding::Saved, None)).await
        }
        StepEnding::TimeUp => {
            interrupt_step(tools, repository, &task, interruption(HandoffEnding::TimeUp, None)).await?;
            if task.long_runs + 1 < LONG_RUNS_BEFORE_PARKING {
                return Ok(());
            }
            Err(StepError::Blocked(format!(
                "it still isn't done after {LONG_RUNS_BEFORE_PARKING} full runs"
            )))
        }
        StepEnding::Waiting => {
            let question = find_awaited_question(tools, task_id, started_at)?;
            interrupt_step(
                tools,
                repository,
                &task,
                interruption(HandoffEnding::Waiting, Some(question)),
            )
            .await
        }
        StepEnding::Failed(reason) => {
            let commit = keep_broken_work(repository, &task, &clone).await;
            if has_begun {
                note_handoff(tools, &task, HandoffEnding::Failed, note_failed(note, &reason), commit)?;
            }
            Err(StepError::Agent(vec![reason]))
        }
        StepEnding::Unavailable(reason) => {
            let commit = keep_broken_work(repository, &task, &clone).await;
            if has_begun {
                note_handoff(tools, &task, HandoffEnding::Saved, note_failed(note, &reason), commit)?;
            }
            Err(StepError::Unavailable(reason))
        }
    }
}

/// Whether what a step left can still be settled, in its folder or from the hub.
async fn has_folder(repository: &ProjectRepository, task: &WorkTask) -> bool {
    let name = name_step_folder(task.id, task.phase);

    task.clone.is_some()
        && (repository.find_step_folder(&name).is_some() || repository.find_kept_work(&name).await.is_some())
}

/// What broke the run matters more than that its work can't be kept.
async fn keep_broken_work(repository: &ProjectRepository, task: &WorkTask, clone: &Path) -> Option<String> {
    repository
        .keep_work(&name_step_folder(task.id, task.phase), clone, &task.title)
        .await
        .inspect_err(|error| tracing::warn!(%error, "the work of a run that failed can't be kept"))
        .ok()
}

/// A run that broke off says why, also when its agent left no word.
fn note_failed(note: Option<StepNote>, reason: &str) -> StepNote {
    note.unwrap_or_else(|| StepNote {
        done: format!("The run broke off without a note: {reason}."),
        next: "Look at `git status` and `git log`, and go on from there.".to_owned(),
        failed_attempts: "Not known.".to_owned(),
    })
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
    }?;
    if !task.phase.is_building()
        && let Err(error) = repository
            .forget_kept_work(&name_step_folder(task.id, task.phase))
            .await
    {
        tracing::warn!(%error, "the work of a finished step stays in the hub");
    }

    Ok(())
}
