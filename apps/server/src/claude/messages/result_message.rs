use serde::Deserialize;
use serde_json::Value;

/// The end of a turn. `subtype` is `success` or why the turn failed, `result` the turn's closing text,
/// which a failed turn has none of, and `structured_output` the answer of a session with an answer
/// schema.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ResultMessage {
    pub subtype: String,
    pub total_cost_usd: f64,
    pub is_error: bool,
    pub session_id: String,
    pub result: Option<String>,
    pub structured_output: Option<Value>,
}
