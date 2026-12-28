use super::add_new::add_new;
use super::add_platform_tasks::add_platform_tasks;
use super::constants::{GAP_LIMIT, MAYBE_THERE_BY_NOW};
use super::step_error::StepError;
use super::work_tools::WorkTools;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::talk::gap::Gap;
use crate::work::talk::speaker::Speaker;
use crate::work::tasks::feature_state::FeatureState;
use crate::work::tasks::task_kind::TaskKind;
use crate::work::tasks::work_task::WorkTask;

/// Has a builder, or the tester where it is about the tester's own tests, put right what the colleagues
/// found missing while they talked, before the feature may pass its test. It starts once the work that is under way is merged, for that may hold it. What comes
/// too late or too often for that is a risk the release names.
pub async fn add_gap_tasks(
    tools: &WorkTools,
    repository: &ProjectRepository,
    feature_id: i64,
    gaps: Vec<Gap>,
) -> Result<(), StepError> {
    let Some(feature) = tools.store.feature(feature_id)? else {
        return Ok(());
    };
    let tasks: Vec<WorkTask> = tools
        .store
        .tasks()?
        .into_iter()
        .filter(|task| task.feature_id == feature_id)
        .collect();
    let new_gaps: Vec<Gap> = gaps
        .into_iter()
        .filter(|gap| {
            tasks
                .iter()
                .all(|task| task.title != gap.title && !task.acceptance.contains(&describe_for_tester(gap)))
        })
        .collect();
    if new_gaps.is_empty() {
        return Ok(());
    }
    let test = tasks
        .iter()
        .find(|task| task.kind == TaskKind::Test && !task.state.is_over())
        .filter(|_| feature.state == FeatureState::Active);
    let raised = tasks.iter().filter(|task| task.is_gap).count();
    let Some(test) = test.filter(|_| raised + new_gaps.len() <= GAP_LIMIT) else {
        tools.store.change_feature(feature_id, |feature| {
            add_new(
                &mut feature.risks,
                new_gaps.iter().map(|gap| format!("Still missing: {}", gap.title)),
            );
        })?;
        return Ok(());
    };

    let (for_tester, new_gaps): (Vec<Gap>, Vec<Gap>) = new_gaps.into_iter().partition(|gap| gap.is_for_tester);
    if !for_tester.is_empty() {
        tools.store.change_task(test.id, |test| {
            add_new(&mut test.acceptance, for_tester.iter().map(describe_for_tester));
        })?;
    }
    if new_gaps.is_empty() {
        return Ok(());
    }

    let titles: Vec<&str> = new_gaps.iter().map(|gap| gap.title.as_str()).collect();
    let word = format!("I made a task of it: {}", titles.join("; "));
    let open_builds: Vec<i64> = tasks
        .iter()
        .filter(|task| task.kind == TaskKind::Build && !task.state.is_over())
        .map(|task| task.id)
        .collect();
    let builds = new_gaps
        .iter()
        .map(|gap| WorkTask {
            description: format!("{}\n\n{MAYBE_THERE_BY_NOW}", gap.description),
            acceptance: vec![gap.acceptance.clone()],
            is_bug: true,
            is_gap: true,
            priority: test.priority,
            ..WorkTask::new(feature_id, &feature.project, TaskKind::Build, &gap.title)
        })
        .collect();
    let was_added = tools.store.add_tasks_from(
        test.id,
        builds,
        &open_builds,
        |test, ids| test.depends_on.extend(ids),
        |_| {},
    )?;
    if !was_added {
        return Ok(());
    }
    tools.talk.report(feature_id, Speaker::Coordinator, &word);

    add_platform_tasks(tools, repository, feature_id).await
}

fn describe_for_tester(gap: &Gap) -> String {
    format!("{}: {} {}", gap.title, gap.description, gap.acceptance)
}
