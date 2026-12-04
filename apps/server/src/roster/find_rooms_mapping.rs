use yaml_edit::{Document, Mapping};

use super::constants::ROOMS_KEY;

/// The `rooms` mapping of an `office.yml`, or None when it has none.
pub fn find_rooms_mapping(document: &Document) -> Option<Mapping> {
    document.as_mapping()?.get_mapping(ROOMS_KEY)
}
