use super::place_feature::place_feature;
use super::place_project::place_project;
use super::queue_place::QueuePlace;
use super::work_target::WorkTarget;
use crate::work::service::work_service::WorkService;

/// Changes the place of a feature in its project, or of a project among the others.
pub fn place_work(work: &WorkService, target: WorkTarget, place: QueuePlace) -> rusqlite::Result<String> {
    match target {
        WorkTarget::Office => {
            Ok("Which one? Give me its number, like “#3 first”, or a project, like “shop: first”.".to_owned())
        }
        WorkTarget::Project(project) => place_project(work, &project, place),
        WorkTarget::Feature(id) => place_feature(work, id, place),
    }
}
