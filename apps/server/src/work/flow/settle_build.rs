use super::add_new::add_new;
use super::change_brain::change_brain;
use super::constants::NOTHING_CHANGED;
use super::find_red_flags::find_red_flags;
use super::open_internal_pull_request::open_internal_pull_request;
use super::step_error::StepError;
use super::step_scope::StepScope;
use crate::work::brain::project_brain::ProjectBrain;
use crate::work::reports::build_report::BuildReport;
use crate::work::repository::constants::CLONE_INTEGRATION_BRANCH;
use crate::work::tasks::task_phase::TaskPhase;
use crate::work::tasks::task_state::TaskState;

/// Checks a builder's work before anybody looks at it, publishes its branch and hands it to the
/// reviewer.
pub async fn settle_build(step: &StepScope<'_>) -> Result<(), StepError> {
    let report: BuildReport = step.read_report()?;
    let repository = step.repository;
    let task = step.task;
    repository
        .commit_leftovers(step.clone, &format!("chore: keep the rest of {}", task.title))
        .await?;
    let files = repository.changed_files(step.clone).await?;
    if files.is_empty() {
        let was_told = task.feedback.iter().any(|told| told == NOTHING_CHANGED);
        if !was_told {
            return Err(StepError::Agent(vec![NOTHING_CHANGED.to_owned()]));
        }
        step.tools.change_running(task.id, |task| {
            task.enter(TaskPhase::Build);
            task.state = TaskState::Done;
        })?;
        return Ok(repository.remove_clone(step.clone)?);
    }
    let problems = find_problems(step, &report, &files);
    if !problems.is_empty() {
        return Err(StepError::Agent(problems));
    }

    let branch = task.branch.clone().unwrap_or_default();
    let commit = repository.publish(step.clone, &branch).await?;
    let pull_request_url = match &task.pull_request_url {
        Some(url) => Some(url.clone()),
        None => open_internal_pull_request(step, &branch, &report.summary).await,
    };
    let today = step.tools.today();
    if !report.decisions.is_empty() {
        change_brain(repository, "docs: note a builder's decisions", |brain| {
            for decision in &report.decisions {
                brain.add_decision(&today, decision);
            }
        })
        .await?;
    }
    step.change_feature(|feature| {
        for decision in &report.decisions {
            if !feature.decisions.contains(decision) {
                feature.decisions.push(decision.clone());
            }
        }
        add_new(
            &mut feature.red_flags,
            report.red_flags.iter().cloned().chain(find_red_flags(&files)),
        );
        add_new(
            &mut feature.risks,
            report
                .not_verified
                .iter()
                .map(|unchecked| format!("The builder left this to the tests: {unchecked}")),
        );
    })?;
    step.tools.change_running(task.id, |task| {
        task.builder_session_id = task.session_id.take();
        task.pull_request_url.clone_from(&pull_request_url);
        task.commit = Some(commit);
        task.enter(TaskPhase::Review);
        task.feedback.clear();
    })?;
    let link = pull_request_url.map(|url| format!("\n{url}")).unwrap_or_default();
    step.report_to_thread(&format!(
        "“{}” is ready for review. {}{link}",
        task.title,
        report.summary.trim()
    ));

    Ok(())
}

fn find_problems(step: &StepScope<'_>, report: &BuildReport, files: &[String]) -> Vec<String> {
    let repository = step.repository;
    let mut problems = Vec::new();
    let theirs = repository.find_forbidden(files, &repository.config.qa_tests);
    if !theirs.is_empty() {
        problems.push(format!(
            "These are the tester's tests, and only the tester changes them: {}. Bring them back as they are in `{CLONE_INTEGRATION_BRANCH}`.",
            theirs.join(", ")
        ));
    }
    let protected = repository.find_forbidden(files, &repository.protected_paths());
    if !protected.is_empty() {
        problems.push(format!(
            "No agent may change these files: {}. Bring them back as they are in `{CLONE_INTEGRATION_BRANCH}`.",
            protected.join(", ")
        ));
    }
    let brain = repository.read_file(&repository.config.brain).unwrap_or_default();
    for rule in report.find_open_rules(&ProjectBrain::read(&brain).rules()) {
        problems.push(format!(
            "Rule {} isn't checked, or is broken. Check your work against it, and list it in `rule_checks`: {}",
            rule.id, rule.text
        ));
    }

    problems
}
