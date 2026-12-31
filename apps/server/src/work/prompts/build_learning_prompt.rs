/// Asks for a project's first brain and how its rules load with less, or for the latter alone when the
/// office knows the project.
pub fn build_learning_prompt(project: &str, is_known: bool, unscoped_rules: &[String]) -> String {
    let (task, answer) = if is_known {
        (
            format!("Say how the rules of `{project}`, the repository in this folder, load with less."),
            "scoped",
        )
    } else {
        (
            format!("Gather the first project brain of `{project}` from the repository in this folder."),
            "rules.scoped",
        )
    };
    if unscoped_rules.is_empty() {
        return task;
    }
    let files: Vec<String> = unscoped_rules.iter().map(|file| format!("- {file}")).collect();

    format!(
        "{task}\n\n## The rules files that load with every request. Answer for each in `{answer}`\n\n{}",
        files.join("\n")
    )
}
