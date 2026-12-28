use super::add_new::add_new;
use super::add_platform_tasks::add_platform_tasks;
use super::change_brain::change_brain;
use super::list_roles::list_roles;
use super::step_error::StepError;
use super::step_scope::StepScope;
use crate::work::reports::plan_report::PlanReport;
use crate::work::tasks::task_kind::TaskKind;
use crate::work::tasks::task_phase::TaskPhase;
use crate::work::tasks::task_state::TaskState;
use crate::work::tasks::work_task::WorkTask;
use crate::work::text::shorten::shorten;

const PLAN_LINE_LENGTH: usize = 300;

/// Turns the plan into tasks, with the test of the whole feature after them all.
pub async fn settle_plan(step: &StepScope<'_>) -> Result<(), StepError> {
    let plan: PlanReport = step.read_report()?;
    if let Some(problem) = plan.find_problem() {
        return Err(StepError::Agent(vec![format!(
            "The plan can't be worked on: {problem}."
        )]));
    }
    let today = step.tools.today();
    change_brain(step.repository, "docs: note the plan's decisions", |brain| {
        for decision in &plan.decisions {
            brain.add_decision(&today, decision);
        }
    })
    .await?;
    let roles: Vec<String> = step
        .tools
        .offices
        .get(&step.feature.project)
        .map(|office| list_roles(office).into_iter().map(|role| role.id).collect())
        .unwrap_or_default();
    let new_task = |kind, title: &str| WorkTask {
        priority: step.feature.priority,
        ..WorkTask::new(step.feature.id, &step.feature.project, kind, title)
    };
    let mut tasks: Vec<WorkTask> = plan
        .tasks
        .iter()
        .map(|planned| WorkTask {
            description: planned.description.clone(),
            acceptance: planned.acceptance.clone(),
            agent: planned.agent.clone().filter(|agent| roles.contains(agent)),
            depends_on: planned
                .depends_on
                .iter()
                .filter_map(|&number| i64::try_from(number).ok())
                .collect(),
            ..new_task(TaskKind::Build, &planned.title)
        })
        .collect();
    let every_build = (1..=tasks.len())
        .filter_map(|number| i64::try_from(number).ok())
        .collect();
    tasks.push(WorkTask {
        depends_on: every_build,
        ..new_task(TaskKind::Test, &format!("Test: {}", plan.title))
    });
    let plan_line = shorten(&plan.plan_line, PLAN_LINE_LENGTH);
    let was_added = step
        .tools
        .store
        .add_tasks_from(step.task.id, tasks, &[], finish_plan, |feature| {
            feature.title.clone_from(&plan.title);
            feature.plan_line.clone_from(&plan_line);
            feature.description.clone_from(&plan.feature_description);
            feature.decisions.extend(plan.decisions.iter().cloned());
            add_new(&mut feature.red_flags, plan.red_flags.iter().map(ToString::to_string));
        })?;
    if !was_added {
        return Ok(());
    }
    step.repository.remove_clone(step.clone)?;
    step.report_to_thread(&describe(&plan));

    add_platform_tasks(step.tools, step.repository, step.feature.id).await
}

fn describe(plan: &PlanReport) -> String {
    let titles = plan.tasks.iter().map(|task| {
        let role = task.agent.as_deref().filter(|agent| !agent.is_empty());

        role.map_or_else(
            || format!("\n- {}", task.title),
            |role| format!("\n- {} ({role})", task.title),
        )
    });

    std::iter::once(format!("My plan: {}", plan.plan_line.trim()))
        .chain(titles)
        .collect()
}

fn finish_plan(plan: &mut WorkTask, _: &[i64]) {
    plan.enter(TaskPhase::Plan);
    plan.state = TaskState::Done;
}
