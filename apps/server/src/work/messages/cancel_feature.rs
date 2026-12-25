use super::constants::HELP;
use crate::work::service::work_service::WorkService;
use crate::work::tasks::feature_state::FeatureState;
use crate::work::tasks::task_kind::TaskKind;
use crate::work::tasks::task_state::TaskState;

/// Gives a feature up for good. What was built of it is merged already, and stays.
pub fn cancel_feature(work: &WorkService, id: Option<i64>) -> rusqlite::Result<String> {
    let store = &work.tools.store;
    let Some(id) = id else {
        return Ok(format!("Say which one, by its number. {HELP}"));
    };
    let mut was_going = false;
    let feature = store.change_feature(id, |feature| {
        was_going = feature.state.is_unfinished();
        if was_going {
            feature.state = FeatureState::Cancelled;
        }
    })?;
    let Some(feature) = feature else {
        return Ok(format!("There is no #{id}."));
    };
    if !was_going {
        return Ok(match feature.state {
            FeatureState::Cancelled => format!("#{id} {} is cancelled already.", feature.title),
            FeatureState::Shipped => format!("#{id} {} is released already.", feature.title),
            _ => format!(
                "#{id} {} is finished and in the release. To keep it out, don't merge the release, and send me what to take back as a new task.",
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
    work.wake.notify_one();
    let rest = if is_built {
        " What was already built of it stays in, and the next release names it."
    } else {
        ""
    };

    Ok(format!("Cancelled #{id} {}.{rest}", feature.title))
}
