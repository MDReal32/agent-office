use std::path::PathBuf;

use indexmap::IndexMap;
use serde_json::Value;

use super::constants::DEFAULT_PERMISSION_MODE;
use super::effort_level::EffortLevel;
use super::program_server::ProgramServer;
use crate::settings::environment::Environment;

/// How a Claude Code session runs: where, with which environment, as whom, and what it may do
/// without asking.
#[derive(Debug, Clone, PartialEq)]
pub struct ClaudeSessionOptions {
    pub cwd: PathBuf,
    pub environment: Environment,
    pub setting_sources: Vec<String>,
    pub permission_mode: String,
    pub agent: Option<String>,
    pub model: Option<String>,
    /// The model Claude Code changes to when `model` is overloaded or gone.
    pub backup_model: Option<String>,
    pub effort: Option<EffortLevel>,
    /// The only tools the session has, or None for every tool Claude Code has.
    pub tools: Option<Vec<String>>,
    pub allowed_tools: Vec<String>,
    /// Takes the place of Claude Code's own system prompt.
    pub system_prompt: Option<String>,
    pub append_system_prompt: String,
    pub resume: Option<String>,
    pub settings: Option<Value>,
    /// The MCP servers the session's host answers for.
    pub mcp_servers: Vec<String>,
    /// The MCP servers Claude Code starts as programs of their own, by name. A session with some gets
    /// none of the workspace's.
    pub program_servers: IndexMap<String, ProgramServer>,
    /// The JSON Schema of the session's closing answer, when it answers in JSON.
    pub output_schema: Option<Value>,
    pub max_turns: Option<u32>,
    /// A one-off session is kept nowhere and gets none of the workspace's MCP servers.
    pub is_one_off: bool,
    pub include_partial_messages: bool,
    pub agent_progress_summaries: bool,
}

impl Default for ClaudeSessionOptions {
    fn default() -> Self {
        Self {
            cwd: PathBuf::new(),
            environment: Environment::new(),
            setting_sources: Vec::new(),
            permission_mode: DEFAULT_PERMISSION_MODE.to_owned(),
            agent: None,
            model: None,
            backup_model: None,
            effort: None,
            tools: None,
            allowed_tools: Vec::new(),
            system_prompt: None,
            append_system_prompt: String::new(),
            resume: None,
            settings: None,
            mcp_servers: Vec::new(),
            program_servers: IndexMap::new(),
            output_schema: None,
            max_turns: None,
            is_one_off: false,
            include_partial_messages: false,
            agent_progress_summaries: false,
        }
    }
}
