use serde::Serialize;

use crate::work::usage::full_hours::FullHours;

/// The hours in which the office may use the whole five-hour limit, whether it is in them now, and the
/// time zone they are told in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FullHoursView {
    #[serde(flatten)]
    pub hours: FullHours,
    pub are_on: bool,
    pub time_zone: String,
}
