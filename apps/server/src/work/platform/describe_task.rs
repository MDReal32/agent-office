use crate::work::tasks::work_task::WorkTask;

/// A task as people read it in the project's task platform.
pub fn describe_task(task: &WorkTask, feature_title: &str) -> String {
    let acceptance: Vec<String> = task.acceptance.iter().map(|point| format!("- {point}")).collect();

    format!(
        "Part of: {feature_title}\n\n{}\n\n{}",
        task.description,
        acceptance.join("\n")
    )
    .trim()
    .to_owned()
}
