use super::add_new::add_new;
use super::add_platform_tasks::add_platform_tasks;
use super::constants::{APP_NOT_USED, NO_BUGS_NAMED, TEST_ROUND_LIMIT};
use super::find_evidence_folder::find_evidence_folder;
use super::find_test_phase::find_next_test_phase;
use super::finish_platform_task::finish_platform_task;
use super::has_open_dependency::has_open_dependency;
use super::keep_test_files::keep_test_files;
use super::list_screenshots::list_screenshots;
use super::step_error::StepError;
use super::step_scope::StepScope;
use crate::work::reports::found_bug::FoundBug;
use crate::work::reports::test_report::TestReport;
use crate::work::reports::test_verdict::TestVerdict;
use crate::work::repository::is_under::is_under;
use crate::work::tasks::feature_state::FeatureState;
use crate::work::tasks::task_kind::TaskKind;
use crate::work::tasks::task_phase::TaskPhase;
use crate::work::tasks::task_state::TaskState;
use crate::work::tasks::test_record::TestRecord;
use crate::work::tasks::work_task::WorkTask;

/// Keeps the tester's new tests, and sends the feature on to its next test, to the release, or back to
/// the builders with a task for each bug.
pub async fn settle_test(step: &StepScope<'_>) -> Result<(), StepError> {
    let report: TestReport = step.read_report()?;
    if report.verdict == TestVerdict::Blocked {
        return Err(refuse_blocked(step, &report.blocked_by)?);
    }
    let has_passed = report.verdict == TestVerdict::Pass && report.bugs.is_empty();
    if has_passed && !report.has_tried_the_feature() {
        return Err(StepError::Agent(vec![APP_NOT_USED.to_owned()]));
    }
    if !has_passed && report.bugs.is_empty() {
        return Err(StepError::Agent(vec![NO_BUGS_NAMED.to_owned()]));
    }

    let tested = step.task.commit.clone().unwrap_or_default();
    let head = keep_test_files(step, &tested).await?;
    let record = TestRecord {
        phase: step.task.phase,
        commit: tested.clone(),
        passed: has_passed,
        tried: report.tried.clone(),
        bugs: report.bugs.iter().map(|bug| bug.title.clone()).collect(),
        not_verified: report.not_verified.clone(),
        screenshots: list_screenshots(&find_evidence_folder(step.repository, step.task)),
    };
    step.change_feature(|feature| {
        if !feature.tests.contains(&record) {
            feature.tests.push(record);
        }
        add_new(&mut feature.risks, report.not_verified.iter().cloned());
    })?;
    step.report_to_thread(&describe(step.task.phase, &report));
    if !has_passed {
        return send_back(step, &report.bugs).await;
    }

    go_on(step, &tested, &head).await
}

fn describe(phase: TaskPhase, report: &TestReport) -> String {
    let place = match phase {
        TaskPhase::TestAlpha => "on alpha",
        TaskPhase::TestMobile => "on the phone",
        _ => "on this machine",
    };
    if report.bugs.is_empty() {
        return format!("I tried it {place}, and it works:\n- {}", report.tried.join("\n- "));
    }
    let bugs: Vec<&str> = report.bugs.iter().map(|bug| bug.title.as_str()).collect();

    format!("I tried it {place}, and it isn't right yet:\n- {}", bugs.join("\n- "))
}

/// A phone that isn't there won't come by trying again, so that waits for the owner; anything else may
/// be this agent's trouble alone.
fn refuse_blocked(step: &StepScope<'_>, reason: &str) -> Result<StepError, StepError> {
    if step.task.phase != TaskPhase::TestMobile {
        return Ok(StepError::Agent(vec![format!("The app couldn't be used: {reason}")]));
    }
    step.tools.change_running(step.task.id, |task| {
        task.report = None;
        task.session_id = None;
        task.clone = None;
    })?;

    Ok(StepError::Blocked(format!("the mobile app can't be tested: {reason}")))
}

async fn send_back(step: &StepScope<'_>, bugs: &[FoundBug]) -> Result<(), StepError> {
    let tasks = bugs
        .iter()
        .map(|bug| WorkTask {
            description: format!(
                "The tester found this bug in the app.\n\nSteps: {}\n\nExpected: {}\n\nWhat happens: {}",
                bug.steps, bug.expected, bug.actual
            ),
            acceptance: vec![
                format!("The steps lead to this: {}", bug.expected),
                "The tester's end-to-end test of it passes, if there is one.".to_owned(),
            ],
            is_bug: true,
            priority: step.task.priority,
            ..WorkTask::new(step.feature.id, &step.feature.project, TaskKind::Build, &bug.title)
        })
        .collect();
    step.tools.store.add_tasks_from(
        step.task.id,
        tasks,
        &[],
        |task, bug_ids| {
            task.start_testing_anew();
            task.depends_on.extend(bug_ids);
            task.test_rounds += 1;
            task.feedback = bugs
                .iter()
                .map(|bug| format!("This was broken: {}. Steps: {}", bug.title, bug.steps))
                .collect();
            if task.test_rounds >= TEST_ROUND_LIMIT {
                task.state = TaskState::Parked;
                task.reason = Some(format!(
                    "{TEST_ROUND_LIMIT} tests in a row found bugs, the last one: {}",
                    bugs.iter().map(|bug| bug.title.as_str()).collect::<Vec<_>>().join("; ")
                ));
            }
        },
        |_| {},
    )?;
    step.repository.remove_clone(step.clone)?;

    add_platform_tasks(step.tools, step.repository, step.feature.id).await
}

async fn go_on(step: &StepScope<'_>, tested: &str, head: &str) -> Result<(), StepError> {
    let config = &step.repository.config;
    let harmless: Vec<String> = config.qa_tests.iter().chain([&config.brain]).cloned().collect();
    let has_moved = step
        .repository
        .files_between(tested, head)
        .await?
        .iter()
        .any(|file| !is_under(file, &harmless));
    if has_moved || has_open_dependency(step.tools, step.task.id)? {
        step.tools.change_running(step.task.id, WorkTask::start_testing_anew)?;
        return Ok(step.repository.remove_clone(step.clone)?);
    }
    if let Some(next) = find_next_test_phase(config, step.task.phase) {
        step.tools.change_running(step.task.id, |task| {
            task.start_testing_anew();
            task.phase = next;
            task.commit = Some(head.to_owned());
        })?;
        return Ok(step.repository.remove_clone(step.clone)?);
    }
    if config.alpha.is_none() && !config.release_without_alpha {
        return Err(StepError::Blocked(
            "it passed the test on this machine, but office.yml names no alpha to test it on; name one, or set release-without-alpha"
                .to_owned(),
        ));
    }

    step.change_feature(|feature| {
        if config.alpha.is_none() {
            add_new(
                &mut feature.risks,
                ["It was tested on the office's machine only: the project has no alpha.".to_owned()],
            );
        }
        if feature.state == FeatureState::Active {
            feature.state = FeatureState::Passed;
            feature.passed_commit = Some(head.to_owned());
        }
    })?;
    step.tools.change_running(step.task.id, |task| {
        task.start_testing_anew();
        task.state = TaskState::Done;
    })?;
    step.repository.remove_clone(step.clone)?;
    finish_platform_task(step).await;

    Ok(())
}
