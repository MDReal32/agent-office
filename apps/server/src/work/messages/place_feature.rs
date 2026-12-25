use super::describe_unknown::describe_unknown;
use super::queue_place::QueuePlace;
use crate::work::service::work_service::WorkService;

/// Changes a feature's place among its project's. One already under way isn't interrupted for it.
pub fn place_feature(work: &WorkService, id: Option<i64>, place: QueuePlace) -> rusqlite::Result<String> {
    let store = &work.tools.store;
    let Some(id) = id else {
        return Ok("Which one? Give me its number, like “#3 first”.".to_owned());
    };
    let features = store.features()?;
    let Some(feature) = features.iter().find(|feature| feature.id == id) else {
        return Ok(describe_unknown(id));
    };
    let others = || {
        features
            .iter()
            .filter(|other| other.project == feature.project && other.id != id && other.state.is_unfinished())
            .map(|other| other.priority)
    };
    let (priority, words) = match place {
        QueuePlace::First => (others().max().unwrap_or(0).max(0) + 1, "goes before the others"),
        QueuePlace::Usual => (0, "waits its turn like usual"),
        QueuePlace::Last => (others().min().unwrap_or(0).min(0) - 1, "goes after the others"),
    };
    store.change_feature(id, |feature| feature.priority = priority)?;
    for task in store.tasks()?.iter().filter(|task| task.feature_id == id) {
        store.change_task(task.id, |task| task.priority = priority)?;
    }
    work.wake.notify_one();

    Ok(format!("Done. “{}” {words} in {} now.", feature.title, feature.project))
}
