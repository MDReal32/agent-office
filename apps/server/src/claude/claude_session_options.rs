use std::collections::HashMap;
use std::path::PathBuf;

/// How a Claude Code session runs: where, with which environment, as whom, and what it may do
/// without asking.
#[derive(Debug, Clone, PartialEq)]
pub struct ClaudeSessionOptions {
    pub cwd: PathBuf,
    pub environment: HashMap<String, String>,
    pub setting_sources: Vec<String>,
    pub permission_mode: String,
    pub agent: Option<String>,
    pub model: Option<String>,
    pub allowed_tools: Vec<String>,
    pub append_system_prompt: String,
    pub resume: Option<String>,
    pub settings: Option<serde_json::Value>,
    pub include_partial_messages: bool,
    pub agent_progress_summaries: bool,
}
