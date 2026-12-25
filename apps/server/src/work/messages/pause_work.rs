use super::describe_unknown::describe_unknown;
use crate::work::service::constants::PAUSED;
use crate::work::service::work_service::WorkService;
use crate::work::tasks::feature_state::FeatureState;

/// Pauses the whole office, or one feature so its project's next one can go on. What runs saves first.
pub fn pause_work(work: &WorkService, id: Option<i64>) -> rusqlite::Result<String> {
    let store = &work.tools.store;
    let Some(id) = id else {
        store.set_value(PAUSED, &true)?;
        work.wake.notify_one();
        return Ok(
            "Okay, we stop here. Everyone saves their work first. Say “resume” when you want us back.".to_owned(),
        );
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
        return Ok(describe_unknown(id));
    };
    if !was_going {
        return Ok(format!(
            "Nobody is working on “{}”, so there's nothing to pause.",
            feature.title
        ));
    }
    work.save_feature(id)?;
    work.wake.notify_one();

    Ok(format!(
        "“{}” is on hold. Say “resume #{id}” when you want it back.",
        feature.title
    ))
}
