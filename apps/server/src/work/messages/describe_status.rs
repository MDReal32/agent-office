use crate::work::release::describe_progress::describe_progress;
use crate::work::service::describe_time::describe_time;
use crate::work::service::describe_usage::describe_usage;
use crate::work::service::work_service::WorkService;
use crate::work::tasks::feature_state::FeatureState;
use crate::work::usage::allowance::Allowance;

/// What runs, waits and is parked, and how much of the plan is used, all from what the office knows.
pub fn describe_status(work: &WorkService) -> rusqlite::Result<String> {
    let tools = &work.tools;
    let tasks = tools.store.tasks()?;
    let mut lines = vec![describe_mode(work)?, describe_usage(&tools.usage.usage())];
    for project in tools.config.projects.keys() {
        let mut features = tools.store.features()?;
        features.retain(|feature| {
            feature.project == *project && !matches!(feature.state, FeatureState::Shipped | FeatureState::Cancelled)
        });
        features.sort_by_key(|feature| (feature.state != FeatureState::Active, feature.id));
        lines.push(String::new());
        if features.is_empty() {
            lines.push(format!("{project}: nothing to do"));
            continue;
        }
        lines.push(format!("{project}:"));
        lines.extend(features.iter().map(|feature| {
            format!(
                "- #{} {}: {}",
                feature.id,
                feature.title,
                describe_progress(feature, &tasks)
            )
        }));
    }

    Ok(lines.join("\n"))
}

fn describe_mode(work: &WorkService) -> rusqlite::Result<String> {
    let running = match work.running_count() {
        0 => "no agent is working".to_owned(),
        1 => "1 agent is working".to_owned(),
        count => format!("{count} agents are working"),
    };
    if work.is_paused()? {
        return Ok(format!("Paused by you; {running}. Say “resume” to go on."));
    }
    let usage = &work.tools.usage;
    let resumes = usage.resume_time().map_or_else(String::new, |time| {
        format!(" I go on at {}.", describe_time(time, &work.tools.company_time()))
    });

    Ok(match usage.allowance() {
        Allowance::Normal => format!("On; {running}."),
        Allowance::FewAgents => format!("On, with fewer agents because of the plan's limits; {running}."),
        Allowance::NoNewTasks => format!("Starting nothing new because of the plan's limits; {running}.{resumes}"),
        Allowance::Pause => format!("Paused because of the plan's limits; {running}.{resumes}"),
        Allowance::Unknown => {
            format!("The plan's usage isn't known, so nothing new starts until it is; {running}.")
        }
    })
}
