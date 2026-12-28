use crate::work::flow::work_tools::WorkTools;
use crate::work::owner::owner_place::OwnerPlace;

/// Where the owner waits for an answer.
pub fn waiting_places(tools: &WorkTools) -> rusqlite::Result<Vec<OwnerPlace>> {
    let mut places = Vec::new();
    for message in tools.store.incoming()? {
        if !places.contains(&message.place) {
            places.push(message.place);
        }
    }
    if places.is_empty() {
        places.push(tools.chat.place());
    }

    Ok(places)
}
