use super::describe_feature_tasks::describe_feature_tasks;
use super::describe_talk::describe_talk;
use super::reading_place::ReadingPlace;
use super::speaker::Speaker;
use super::thread_part::ThreadPart;
use super::turn::Turn;
use crate::work::brain::describe_brain::describe_brain;
use crate::work::flow::work_tools::WorkTools;
use crate::work::repository::project_repository::ProjectRepository;

/// What a colleague needs to know to say something useful.
pub fn build_reply_prompt(
    tools: &WorkTools,
    repository: &ProjectRepository,
    turn: &Turn,
    place: &ReadingPlace,
) -> rusqlite::Result<String> {
    let feature = &turn.feature;
    let mut parts = vec![format!(
        "The feature of `{}` is “{}”. {}",
        feature.project, feature.title, feature.description
    )];
    if turn.speaker != Speaker::Tester {
        let brain = repository.read_file(&repository.config.brain).unwrap_or_default();
        let brain = describe_brain(&brain, &repository.config.brain);
        parts.push(format!("## The project brain\n\n{brain}"));
        let tasks = describe_feature_tasks(&tools.store, feature.id)?;
        parts.push(format!("## Its tasks\n\n{tasks}\n\n{}", describe_place(place)));
    }
    if let Some(thread) = describe_talk(&tools.talk, feature.id, turn.speaker, ThreadPart::Newest)? {
        parts.push(format!("## The thread so far\n\n{}", thread.text));
    }
    parts.push(match (&turn.message, &turn.question) {
        (Some(message), _) => format!(
            "## Your turn\n\nThe {} turned to you: {}",
            message.speaker.name(),
            message.text
        ),
        (None, Some(question)) => format!(
            "## Your turn\n\nThe {} asked, and nobody has answered yet: {}\n\nAnswer it if the brain, the plan or the code tells you enough. If not, say so and turn to the colleague who most likely knows.",
            question.asker.name(),
            question.text
        ),
        (None, None) => "## Your turn\n\nSay what you have to add.".to_owned(),
    });

    Ok(parts.join("\n\n"))
}

fn describe_place(place: &ReadingPlace) -> String {
    match &place.task_title {
        Some(title) => format!("Your folder shows the work on “{title}”, which isn't merged yet."),
        None => "Your folder shows the project as merged so far. Work that isn't merged yet exists, but not in it."
            .to_owned(),
    }
}
