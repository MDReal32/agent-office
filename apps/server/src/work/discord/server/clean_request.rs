use serde::{Deserialize, Serialize};

use super::clean_report::CleanReport;
use crate::work::owner::owner_place::OwnerPlace;

/// The owner asked for a clean of a server, and hears what changed where they asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CleanRequest {
    pub asked_at: i64,
    pub place: OwnerPlace,
    /// The server the owner meant, which is the only one the wish is ever carried out on.
    pub server_id: String,
    /// What the tries so far changed, so the owner hears of all of it however often the clean has to
    /// start again.
    pub changed: CleanReport,
}
