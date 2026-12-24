use serde::Deserialize;

/// A usage window as Claude Code reports it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct UsageWindow {
    pub utilization: Option<f64>,
    pub resets_at: Option<String>,
}
