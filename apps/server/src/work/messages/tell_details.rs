use crate::work::owner::constants::UNTOLD_REST;
use crate::work::owner::owner_place::OwnerPlace;
use crate::work::service::work_service::WorkService;

/// The rest of the last message there that was too long.
pub fn tell_details(work: &WorkService, place: &OwnerPlace) -> rusqlite::Result<String> {
    let store = &work.tools.store;
    let key = format!("{UNTOLD_REST}{}", place.key());
    let rest: String = store.value(&key)?.unwrap_or_default();
    if rest.is_empty() {
        return Ok("That was all I had. Ask me about anything you want to know more of.".to_owned());
    }
    store.set_value(&key, &"")?;

    Ok(rest)
}
