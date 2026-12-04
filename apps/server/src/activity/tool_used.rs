use serde::Deserialize;

use super::activity_source::ActivitySource;
use super::tool_input::ToolInput;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ToolUsed {
    #[serde(flatten)]
    pub source: ActivitySource,
    pub tool_name: String,
    pub tool_use_id: String,
    pub assistant_message_id: Option<String>,
    pub assistant_text: Option<String>,
    pub tool_input: Option<ToolInput>,
}
