use super::add_new::add_new;
use super::change_brain::change_brain;
use super::comment_on_pull_request::comment_on_pull_request;
use super::constants::{CHECKS_NOT_RUN, CHECKS_REASON_LENGTH, NO_REASON_NAMED, REPORT_UNREADABLE};
use super::finish_platform_task::finish_platform_task;
use super::name_reading_folder::name_reading_folder;
use super::name_step_folder::name_step_folder;
use super::step_error::StepError;
use super::step_scope::StepScope;
use crate::work::queue::note_failure::note_failure;
use crate::work::reports::project_checks::ProjectChecks;
use crate::work::reports::review_reason::ReviewReason;
use crate::work::reports::review_report::ReviewReport;
use crate::work::reports::review_verdict::ReviewVerdict;
use crate::work::repository::constants::CLONE_INTEGRATION_BRANCH;
use crate::work::repository::merge_outcome::MergeOutcome;
use crate::work::tasks::task_phase::TaskPhase;
use crate::work::tasks::task_state::TaskState;
use crate::work::text::shorten::shorten;

/// Merges exactly the commit the reviewer approved, or sends the task back and keeps what it was sent
/// back for as rules.
pub async fn settle_review(step: &StepScope<'_>) -> Result<(), StepError> {
    let report: ReviewReport = step.read_report()?;
    step.change_feature(|feature| add_new(&mut feature.red_flags, report.red_flags.iter().map(ToString::to_string)))?;
    if report.verdict == ReviewVerdict::Reject {
        if report.reasons.is_empty() {
            return Err(StepError::Agent(vec![format!(
                "{REPORT_UNREADABLE} A rejection needs its reasons."
            )]));
        }
        return send_back(step, &report.reasons).await;
    }

    if report.checks == ProjectChecks::Blocked {
        return Err(refuse_unchecked(step, report.checks_not_run.trim())?);
    }
    let Some(commit) = &step.task.commit else {
        return Err(StepError::Unavailable("the reviewed commit isn't known".to_owned()));
    };
    let message = format!("Merge the reviewed task: {}", step.task.title);
    if let MergeOutcome::Conflict(files) = step.repository.integrate(commit, &message).await? {
        step.repository.remove_clone(step.clone)?;
        step.tools.change_running(step.task.id, |task| {
            task.enter(TaskPhase::Fix);
            task.feedback = vec![format!(
                "It was approved, but other work was merged meanwhile and conflicts with it in {}. Merge `{CLONE_INTEGRATION_BRANCH}` into your branch and keep what both sides meant.",
                files.join(", ")
            )];
        })?;
        step.report_to_thread(&format!(
            "“{}” is fine, but it conflicts with what was merged meanwhile, so it goes back once more.",
            step.task.title
        ));
        return Ok(());
    }
    step.repository.remove_clone(step.clone)?;
    if let Some(copy) = step.repository.find_clone(&name_reading_folder(step.task.id)) {
        step.repository.remove_clone(&copy)?;
    }
    let folder = name_step_folder(step.task.id, TaskPhase::Build);
    if !step.repository.remove_merged_folder(&folder).await? {
        tracing::warn!(
            folder,
            "a merged task's folder holds work that isn't pushed, so it stays"
        );
        step.report_to_thread(&format!(
            "The folder of “{}” stays, because something in it isn't on the remote.",
            step.task.title
        ));
    }
    step.change_feature(|feature| add_new(&mut feature.unchecked, report.still_unchecked.iter().cloned()))?;
    step.tools.change_running(step.task.id, |task| {
        task.enter(TaskPhase::Review);
        task.state = TaskState::Done;
    })?;
    step.report_to_thread(&format!(
        "“{}” is approved and merged. {}",
        step.task.title,
        report.summary.trim()
    ));
    finish_platform_task(step).await;

    Ok(())
}

/// One reviewer may have missed the way to run them; when it finds none a second time, the setup lacks
/// something only the owner can give it. The report is forgotten, so that another review follows once
/// the owner did.
fn refuse_unchecked(step: &StepScope<'_>, reason: &str) -> rusqlite::Result<StepError> {
    let was_told = step.task.feedback.iter().any(|told| told == CHECKS_NOT_RUN);
    if !was_told {
        return Ok(StepError::Agent(vec![CHECKS_NOT_RUN.to_owned()]));
    }
    step.tools.change_running(step.task.id, |task| task.report = None)?;
    let reason = if reason.is_empty() { NO_REASON_NAMED } else { reason };

    Ok(StepError::Blocked(format!(
        "it is built, but the project's checks can't run here, so it isn't merged: {}",
        shorten(reason.trim_end_matches('.'), CHECKS_REASON_LENGTH)
    )))
}

async fn send_back(step: &StepScope<'_>, reasons: &[ReviewReason]) -> Result<(), StepError> {
    change_brain(step.repository, "docs: keep the lessons of a review", |brain| {
        for reason in reasons {
            brain.add_lesson(&reason.rule);
        }
    })
    .await?;
    let problems: Vec<String> = reasons.iter().map(describe).collect();
    if let Some(url) = &step.task.pull_request_url {
        comment_on_pull_request(step.repository, url, &problems).await;
    }
    step.repository.remove_clone(step.clone)?;
    let now = step.tools.clock.now();
    step.tools.change_running(step.task.id, |task| {
        task.enter(TaskPhase::Fix);
        task.feedback.clone_from(&problems);
        note_failure(task, &format!("the review found: {}", problems.join(" ")), now);
        if task.state == TaskState::Waiting {
            task.waits_until = None;
        }
    })?;
    step.report_to_thread(&format!(
        "“{}” goes back:\n- {}",
        step.task.title,
        problems.join("\n- ")
    ));

    Ok(())
}

fn describe(reason: &ReviewReason) -> String {
    if reason.file.trim().is_empty() {
        return reason.problem.clone();
    }

    format!("{}: {}", reason.file, reason.problem)
}
