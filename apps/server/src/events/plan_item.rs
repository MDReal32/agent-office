use serde::{Deserialize, Serialize};

use super::plan_item_status::PlanItemStatus;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanItem {
    pub content: String,
    pub status: PlanItemStatus,
}
