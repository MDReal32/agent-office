use serde::{Deserialize, Serialize};

use crate::work::owner::owner_place::OwnerPlace;

/// The owner asked for a clean of a server, and hears what changed where they asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CleanRequest {
    pub asked_at: i64,
    pub place: OwnerPlace,
    /// The server the owner meant, which is the only one the wish is ever carried out on.
    pub server_id: String,
}
