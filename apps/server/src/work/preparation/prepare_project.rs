use super::build_preparation_task::build_preparation_task;
use crate::work::flow::apply_learning::apply_learning;
use crate::work::flow::is_learned::is_learned;
use crate::work::flow::settle_rules::settle_rules;
use crate::work::flow::work_tools::WorkTools;
use crate::work::talk::ask_reader::ask_reader;

/// Has the coordinator read a project, puts its rules in order and writes its first brain when it has
/// none. Answers what was done.
pub async fn prepare_project(tools: &WorkTools, project: &str) -> Result<String, String> {
    let repository = tools.repository_of(project).ok_or("the project is gone")?;
    repository.refresh().await.map_err(|error| error.to_string())?;
    let was_learned = is_learned(&repository);
    let Some(task) = build_preparation_task(tools, &repository) else {
        return Ok("Its rules were in order already.".to_owned());
    };
    let answer = ask_reader(tools, &repository, task).await?;
    if was_learned {
        let report = serde_json::from_value(answer).map_err(|error| error.to_string())?;
        let change = settle_rules(&repository, report)
            .await
            .map_err(|error| error.to_string())?;
        return Ok(change.describe());
    }
    let report = serde_json::from_value(answer).map_err(|error| error.to_string())?;
    let change = apply_learning(&repository, report)
        .await
        .map_err(|error| error.to_string())?;

    Ok(format!("The office knows the project now. {}", change.describe()))
}
