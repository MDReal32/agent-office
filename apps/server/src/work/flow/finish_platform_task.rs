use super::step_scope::StepScope;

pub async fn finish_platform_task(step: &StepScope<'_>) {
    let Some(platform_task) = &step.task.platform_task else {
        return;
    };
    if let Err(reason) = step.tools.platform.finish(step.repository, platform_task).await {
        tracing::warn!(reason, "a finished task can't be closed in the project's task platform");
    }
}
