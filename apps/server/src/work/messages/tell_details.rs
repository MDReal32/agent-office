use crate::work::owner::constants::UNTOLD_REST;
use crate::work::service::work_service::WorkService;

/// The rest of the last message that was too long.
pub fn tell_details(work: &WorkService) -> rusqlite::Result<String> {
    let store = &work.tools.store;
    let rest: String = store.value(UNTOLD_REST)?.unwrap_or_default();
    if rest.is_empty() {
        return Ok("That was all I had. Ask me about anything you want to know more of.".to_owned());
    }
    store.set_value(UNTOLD_REST, &"")?;

    Ok(rest)
}
