use super::idea::Idea;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::talk::speaker::Speaker;

/// What the coordinator needs to know to design an idea anew.
pub fn build_idea_prompt(repository: &ProjectRepository, idea: &Idea) -> String {
    let brain = repository.read_file(&repository.config.brain).unwrap_or_default();
    let post: Vec<String> = idea
        .words
        .iter()
        .map(|word| {
            let name = if word.speaker == Speaker::Owner {
                "the owner"
            } else {
                "you"
            };

            format!("- {name}: {}", word.text.replace('\n', "\n  "))
        })
        .collect();

    format!(
        "The idea “{}” is for `{}`.\n\n## The project brain\n\n{}\n\n## Its post so far\n\n{}\n\n## Your turn\n\nAnswer what the owner wrote since you last did.",
        idea.title,
        idea.project,
        brain.trim(),
        post.join("\n")
    )
}
