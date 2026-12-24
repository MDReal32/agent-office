use serde::Serialize;

/// One usage window: how much of it is used, from 0 to 100, and when it starts again, None when
/// Claude does not say.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanLimitWindow {
    pub utilization: f64,
    pub resets_at: Option<String>,
}
