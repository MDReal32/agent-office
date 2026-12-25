use super::choose_project::choose_project;
use super::constants::HELP;
use crate::work::flow::change_brain::change_brain;
use crate::work::flow::step_error::StepError;
use crate::work::flow::work_tools::WorkTools;
use crate::work::text::one_line::one_line;

/// Writes what the owner corrected into the project's brain, where every later plan and build heeds it.
pub async fn keep_rule(tools: &WorkTools, project: Option<&str>, text: &str) -> Result<String, StepError> {
    let Some((project, is_guess)) = choose_project(tools, project, text)? else {
        return Ok(HELP.to_owned());
    };
    let Some(repository) = tools.repositories.get(&project) else {
        return Ok(HELP.to_owned());
    };
    repository.refresh().await?;
    let mut id = String::new();
    change_brain(repository, "docs: keep a rule of the owner's", |brain| {
        id = brain.add_owner_rule(text);
    })
    .await?;
    let guess = if is_guess {
        " (you didn't name the project, so I took the most likely one)"
    } else {
        ""
    };

    Ok(format!("Kept as rule {id} of {project}{guess}: {}", one_line(text)))
}
