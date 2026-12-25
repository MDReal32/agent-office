use std::path::Path;

use super::constants::{COMPANY_BRIEF_INSTRUCTIONS, PROJECT_SETTING_SOURCE, SEARCH_TOOLS};
use super::session_role::SessionRole;
use crate::claude::claude_session_options::ClaudeSessionOptions;
use crate::roster::constants::{OFFICE_TOOLS_SERVER, PROPOSE_AGENT_TOOL_NAME};
use crate::settings::environment::Environment;

/// A session runs from the workspace root with only the project's settings and the agents'
/// environment, as `role`, with the office's own tools, resuming `resume` when it is given.
pub fn build_session_options(
    workspace_root: &Path,
    agent_environment: &Environment,
    resume: Option<String>,
    role: SessionRole,
) -> ClaudeSessionOptions {
    ClaudeSessionOptions {
        cwd: workspace_root.to_path_buf(),
        environment: agent_environment.clone(),
        setting_sources: vec![PROJECT_SETTING_SOURCE.to_owned()],
        agent: role.agent,
        model: role.model,
        backup_model: role.backup_model,
        effort: role.effort,
        allowed_tools: SEARCH_TOOLS
            .into_iter()
            .chain([PROPOSE_AGENT_TOOL_NAME])
            .map(str::to_owned)
            .collect(),
        append_system_prompt: format!("{}\n{COMPANY_BRIEF_INSTRUCTIONS}", role.instructions),
        resume,
        settings: role.settings,
        mcp_servers: vec![OFFICE_TOOLS_SERVER.to_owned()],
        include_partial_messages: true,
        agent_progress_summaries: true,
        ..ClaudeSessionOptions::default()
    }
}
