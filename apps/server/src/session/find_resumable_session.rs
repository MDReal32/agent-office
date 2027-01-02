use std::path::Path;

use crate::claude::claude_session_exists::claude_session_exists;
use crate::settings::environment::Environment;

/// The saved session, if Claude Code still has it to resume.
pub fn find_resumable_session(
    saved_session_id: Option<String>,
    workspace_root: &Path,
    agent_environment: &Environment,
) -> Option<String> {
    let session_id = saved_session_id?;
    if claude_session_exists(&session_id, workspace_root, agent_environment) {
        return Some(session_id);
    }
    tracing::warn!(
        session_id,
        "the saved session is gone from Claude Code, so a new one starts"
    );

    None
}
