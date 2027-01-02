use crate::work::chat::constants::OFFICE_SOURCE;
use crate::work::owner::owner_place::OwnerPlace;

/// A message of the owner's the office hasn't acted on yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomingMessage {
    pub id: i64,
    /// Its name where it was written.
    pub source_id: String,
    pub place: OwnerPlace,
    pub text: String,
    pub image_ids: Vec<String>,
}

impl IncomingMessage {
    pub fn is_from_office(&self) -> bool {
        self.source_id.starts_with(OFFICE_SOURCE)
    }
}
