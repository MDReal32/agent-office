use serde::Deserialize;

/// The end of a turn. `result` is the turn's closing text, which a failed turn has none of.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ResultMessage {
    pub total_cost_usd: f64,
    pub is_error: bool,
    pub session_id: String,
    pub result: Option<String>,
}
