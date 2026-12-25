use crate::work::service::constants::PAUSED;
use crate::work::service::work_service::WorkService;
use crate::work::tasks::feature_state::FeatureState;

/// Pauses the whole office, or one feature so its project's next one can go on. What runs saves first.
pub fn pause_work(work: &WorkService, id: Option<i64>) -> rusqlite::Result<String> {
    let store = &work.tools.store;
    let Some(id) = id else {
        store.set_value(PAUSED, &true)?;
        work.wake.notify_one();
        return Ok("Paused. What runs is being saved. Say “resume” to go on.".to_owned());
    };
    let mut was_going = false;
    let feature = store.change_feature(id, |feature| {
        was_going = matches!(feature.state, FeatureState::Active | FeatureState::Queued);
        if was_going {
            feature.state = FeatureState::Parked;
            feature.reason = Some("you paused it".to_owned());
        }
    })?;
    let Some(feature) = feature else {
        return Ok(format!("There is no #{id}."));
    };
    if !was_going {
        return Ok(format!("#{id} {} isn't being worked on.", feature.title));
    }
    work.save_feature(id)?;
    work.wake.notify_one();

    Ok(format!(
        "Paused #{id} {}. Say “resume #{id}” to go on with it.",
        feature.title
    ))
}
