use super::project_config::ProjectConfig;
use super::require_workspace_path::require_workspace_path;
use super::work_config::WorkConfig;
use crate::validation::require_filled::require_filled;
use crate::work::text::parse_time_of_day::parse_time_of_day;

/// Checks the `work` section, naming the first wrong field.
pub fn validate_work_config(work: &WorkConfig) -> Result<(), String> {
    let usage = work.usage;
    if !(usage.few_agents_from <= usage.no_new_tasks_from
        && usage.no_new_tasks_from <= usage.pause_from
        && usage.pause_from <= 100)
    {
        return Err(
            "work.usage: few-agents-from, no-new-tasks-from and pause-from must rise and end at most at 100".to_owned(),
        );
    }
    if work.parallel_agents == 0 || work.few_agents == 0 {
        return Err("work.parallel-agents: and few-agents must be at least 1".to_owned());
    }
    if parse_time_of_day(&work.release_time).is_none() {
        return Err("work.release-time: must be a time such as 18:00".to_owned());
    }
    let chat = &work.owner_chat;
    for (name, amount) in [
        ("wait-for-more-seconds", chat.wait_for_more_seconds),
        ("news-every-minutes", chat.news_every_minutes),
        (
            "coordinator-answers-after-minutes",
            chat.coordinator_answers_after_minutes,
        ),
        ("owner-asked-after-minutes", chat.owner_asked_after_minutes),
    ] {
        if amount < 0 {
            return Err(format!("work.owner-chat.{name}: must not be less than 0"));
        }
    }
    for (name, time) in [("from", &chat.quiet_hours.from), ("to", &chat.quiet_hours.to)] {
        if parse_time_of_day(time).is_none() {
            return Err(format!(
                "work.owner-chat.quiet-hours.{name}: must be a time such as 09:00"
            ));
        }
    }
    require_filled("work.model", &work.model)?;
    let agents = &work.agents;
    if agents.builder.is_some() && (agents.builder == agents.reviewer || agents.builder == agents.tester) {
        return Err("work.agents.builder: must be another agent than the reviewer and the tester".to_owned());
    }
    for (name, project) in &work.projects {
        validate_project(name, project)?;
    }

    Ok(())
}

fn validate_project(name: &str, project: &ProjectConfig) -> Result<(), String> {
    require_filled("work.projects", name)?;
    if !name
        .chars()
        .all(|letter| letter.is_ascii_alphanumeric() || "-_".contains(letter))
    {
        return Err(format!(
            "work.projects.{name}: a project's name holds only letters, digits, - and _; put the rest in also-called"
        ));
    }
    let field = |setting: &str| format!("work.projects.{name}.{setting}");
    if let Some(directory) = &project.directory {
        require_filled(&field("directory"), directory)?;
    }
    require_filled(&field("integration-branch"), &project.integration_branch)?;
    if project.base_branch.as_ref() == Some(&project.integration_branch) {
        return Err(format!(
            "{}: must be another branch than base-branch, which only the owner merges to",
            field("integration-branch")
        ));
    }
    require_workspace_path(&field("brain"), &project.brain)?;
    require_workspace_path(&field("code-pages"), &project.code_pages)?;
    if project.qa_tests.is_empty() {
        return Err(format!("{}: must name at least one path", field("qa-tests")));
    }
    for path in &project.qa_tests {
        require_workspace_path(&field("qa-tests"), path)?;
    }
    if let Some(variable) = project.environment.keys().find(|variable| !is_variable_name(variable)) {
        return Err(format!(
            "{}: “{variable}” isn't a variable's name; use letters, digits and _",
            field("environment")
        ));
    }
    if let Some(alpha) = &project.alpha {
        require_filled(&field("alpha.url"), &alpha.url)?;
        if alpha.branch.is_some() && alpha.branch == project.base_branch {
            return Err(format!(
                "{}: must be another branch than base-branch, which only the owner merges to",
                field("alpha.branch")
            ));
        }
    }
    if let Some(production) = &project.production
        && !is_web_address(&production.url)
    {
        return Err(format!(
            "{}: must be a full address, such as https://example.org",
            field("production.url")
        ));
    }

    Ok(())
}

fn is_variable_name(name: &str) -> bool {
    !name.starts_with(|first: char| first.is_ascii_digit())
        && !name.is_empty()
        && name
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || letter == '_')
}

fn is_web_address(address: &str) -> bool {
    url::Url::parse(address).is_ok_and(|address| matches!(address.scheme(), "http" | "https"))
}
