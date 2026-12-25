use serde::Deserialize;
use serde_json::Value;

/// What Discord's gateway sends.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct GatewayPayload {
    pub op: u64,
    #[serde(default)]
    pub d: Value,
    #[serde(default)]
    pub s: Option<u64>,
    #[serde(default)]
    pub t: Option<String>,
}
