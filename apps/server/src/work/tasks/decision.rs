use serde::{Deserialize, Serialize};

/// Something an agent decided without the owner.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decision {
    pub decision: String,
    pub reason: String,
    #[serde(default)]
    pub rejected: String,
}
