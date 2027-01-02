use super::add_new::add_new;
use super::step_error::StepError;
use super::work_tools::WorkTools;
use crate::work::platform::describe_task::describe_task;
use crate::work::repository::project_repository::ProjectRepository;

/// Writes a feature's tasks down in the project's task platform, those that aren't there yet.
pub async fn add_platform_tasks(
    tools: &WorkTools,
    repository: &ProjectRepository,
    feature_id: i64,
) -> Result<(), StepError> {
    let Some(feature) = tools
        .store
        .feature(feature_id)?
        .filter(|_| repository.config.tasks.is_some())
    else {
        return Ok(());
    };
    for task in tools.store.tasks()? {
        let is_missing = task.platform_task.is_none() && task.feature_id == feature_id && task.kind.is_shown();
        if !is_missing {
            continue;
        }
        match tools
            .platform
            .add(repository, &task.title, &describe_task(&task, &feature.title))
            .await
        {
            Ok(platform_task) => {
                tools
                    .store
                    .change_task(task.id, |task| task.platform_task = platform_task)?;
            }
            Err(reason) => {
                tracing::warn!(reason, "a task can't be written down in the project's task platform");
                tools.store.change_feature(feature_id, |feature| {
                    add_new(
                        &mut feature.risks,
                        ["Some tasks couldn't be written down in the project's task platform.".to_owned()],
                    );
                })?;
                return Ok(());
            }
        }
    }

    Ok(())
}
