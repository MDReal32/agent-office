use crate::work::release::describe_progress::describe_progress;
use crate::work::service::describe_time::describe_time;
use crate::work::service::describe_usage::describe_usage;
use crate::work::service::work_service::WorkService;
use crate::work::tasks::feature_state::FeatureState;
use crate::work::usage::allowance::Allowance;

/// What runs, waits and is parked, in every project or in `only`, and how much of the plan is used, all from what the office knows.
pub fn describe_status(work: &WorkService, only: Option<&str>) -> rusqlite::Result<String> {
    let tools = &work.tools;
    let tasks = tools.store.tasks()?;
    let mut lines = vec![
        describe_mode(work)?,
        format!("Claude usage: {}", describe_usage(&tools.usage.usage())),
    ];
    let queues = work.project_queues()?;
    let known = tools.projects();
    let is_meant = |project: &&String| only.is_none_or(|only| only == *project);
    for project in known.configs.keys().filter(is_meant) {
        let mark = if queues.is_paused(project) {
            " (on hold)"
        } else if queues.first.as_ref() == Some(project) {
            " (goes first)"
        } else {
            ""
        };
        let mut features = tools.store.features()?;
        features.retain(|feature| {
            feature.project == *project && !matches!(feature.state, FeatureState::Shipped | FeatureState::Cancelled)
        });
        features.sort_by_key(|feature| (feature.state != FeatureState::Active, feature.id));
        lines.push(String::new());
        if features.is_empty() {
            lines.push(format!("{project}{mark}: nothing to do"));
            continue;
        }
        lines.push(format!("{project}{mark}:"));
        lines.extend(features.iter().map(|feature| {
            format!(
                "- {} (#{}): {}",
                feature.title,
                feature.id,
                describe_progress(feature, &tasks)
            )
        }));
    }

    Ok(lines.join("\n"))
}

fn describe_mode(work: &WorkService) -> rusqlite::Result<String> {
    let count = work.running_count();
    if work.is_paused()? {
        let saving = if count == 0 {
            ""
        } else {
            " The last ones are saving their work."
        };
        return Ok(format!(
            "We're paused, like you asked.{saving} Say “resume” and we go on."
        ));
    }
    let working = match count {
        0 => "Nobody is working right now.".to_owned(),
        1 => "One of us is working right now.".to_owned(),
        _ => format!("{count} of us are working right now."),
    };
    let usage = &work.tools.usage;
    let resumes = usage.resume_time().map_or_else(String::new, |time| {
        format!(
            " It goes on by itself {}.",
            describe_time(time, &work.tools.company_time())
        )
    });
    let takes_new = usage.new_jobs_time().map_or_else(String::new, |time| {
        format!(" New ones start {}.", describe_time(time, &work.tools.company_time()))
    });

    Ok(match usage.allowance() {
        Allowance::Normal => working,
        Allowance::FewAgents => {
            format!("{working} The office keeps the team small, because we're getting close to our Claude limit.")
        }
        Allowance::NoNewJobs => {
            format!(
                "{working} We're close to our Claude limit, so the office only finishes the jobs it began.{takes_new}"
            )
        }
        Allowance::NoNewTasks => {
            format!("{working} Our Claude limit is almost used up, so the office starts nothing new.{resumes}")
        }
        Allowance::Pause => {
            format!("We hit our Claude limit, so the office saves everything and waits.{resumes}")
        }
        Allowance::Unknown => {
            format!("{working} The office can't see our Claude usage, so it starts nothing new until it can.")
        }
    })
}
