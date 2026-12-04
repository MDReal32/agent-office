use std::path::Path;

use super::constants::{DEFAULT_PERMISSION_MODE, PROJECT_SETTING_SOURCE, SEARCH_TOOLS};
use super::session_role::SessionRole;
use crate::claude::claude_session_options::ClaudeSessionOptions;
use crate::settings::environment::Environment;

// TODO: add the office's own tools, propose_agent first, with the agent drafter in step 14 group 4.
/// A session runs from the workspace root with only the project's settings and the agents'
/// environment, as `role`, resuming `resume` when it is given.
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
        permission_mode: DEFAULT_PERMISSION_MODE.to_owned(),
        agent: role.agent,
        model: role.model,
        allowed_tools: SEARCH_TOOLS.map(str::to_owned).to_vec(),
        append_system_prompt: role.instructions,
        resume,
        settings: role.settings,
        include_partial_messages: true,
        agent_progress_summaries: true,
    }
}
