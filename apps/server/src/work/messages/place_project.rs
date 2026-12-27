use super::queue_place::QueuePlace;
use crate::work::projects::constants::PROJECT_QUEUES;
use crate::work::projects::project_queues::ProjectQueues;
use crate::work::service::work_service::WorkService;

/// Puts a project before the others, until the owner puts another there or takes it back.
pub fn place_project(work: &WorkService, project: &str, place: QueuePlace) -> rusqlite::Result<String> {
    let is_first = place == QueuePlace::First;
    work.tools
        .store
        .change_value(PROJECT_QUEUES, |queues: &mut ProjectQueues| {
            if is_first {
                queues.first = Some(project.to_owned());
                return;
            }
            queues.first.take_if(|first| first == project);
            queues.messaged.take_if(|messaged| messaged == project);
        })?;
    work.wake.notify_one();

    Ok(match place {
        QueuePlace::First => format!(
            "Done. {project} goes first now, and the other projects still get their turns. Say “{project}: normal priority” to undo it."
        ),
        QueuePlace::Usual => format!("Done. {project} waits its turn like the other projects."),
        QueuePlace::Last => format!(
            "Done. {project} no longer goes before the others, but it still gets its turns. To hold it, say “{project}: pause”."
        ),
    })
}
