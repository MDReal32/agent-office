use serde::{Deserialize, Serialize};

/// Something the office couldn't find out: why it matters, what it takes for true meanwhile, and the
/// founder's answer once there is one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BriefQuestion {
    pub question: String,
    pub why: String,
    pub guess: String,
    #[serde(default)]
    pub answer: Option<String>,
}
