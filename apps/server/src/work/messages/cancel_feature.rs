use super::describe_unknown::describe_unknown;
use crate::work::owner::feature_topic::feature_topic;
use crate::work::service::work_service::WorkService;
use crate::work::tasks::feature_state::FeatureState;
use crate::work::tasks::task_kind::TaskKind;
use crate::work::tasks::task_state::TaskState;

/// Gives a feature up for good. What was built of it is merged already, and stays.
pub fn cancel_feature(work: &WorkService, id: Option<i64>) -> rusqlite::Result<String> {
    let store = &work.tools.store;
    let Some(id) = id else {
        return Ok("Which one? Give me its number, like “cancel #3”.".to_owned());
    };
    let mut was_going = false;
    let feature = store.change_feature(id, |feature| {
        was_going = feature.state.is_unfinished();
        if was_going {
            feature.state = FeatureState::Cancelled;
        }
    })?;
    let Some(feature) = feature else {
        return Ok(describe_unknown(id));
    };
    if !was_going {
        return Ok(match feature.state {
            FeatureState::Cancelled => format!("“{}” is already dropped.", feature.title),
            FeatureState::Shipped => format!("“{}” is already released.", feature.title),
            _ => format!(
                "“{}” is done and already in the release. If you don't want it, don't merge the release, and tell me what to take out as a new task.",
                feature.title
            ),
        });
    }
    let mut is_built = false;
    let mut tasks = store.tasks()?;
    tasks.retain(|task| task.feature_id == id);
    for task in &tasks {
        store.change_task(task.id, |task| {
            if task.state == TaskState::Done {
                is_built |= task.kind == TaskKind::Build;
            } else {
                task.state = TaskState::Cancelled;
            }
        })?;
        work.stop_task(task.id);
    }
    store.forget_note(&feature_topic(id))?;
    work.wake.notify_one();
    let rest = if is_built {
        " What we already built of it stays in, and the next release will say so."
    } else {
        ""
    };

    Ok(format!("Okay, “{}” is dropped.{rest}", feature.title))
}
