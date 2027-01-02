use std::sync::Arc;

use super::step_host::StepHost;
use crate::claude::claude_session_options::ClaudeSessionOptions;

/// A step ready to start: its session, its prompt and whose desk it is drawn at.
#[derive(Debug, Clone)]
pub struct StepRun {
    pub options: ClaudeSessionOptions,
    pub host: Arc<StepHost>,
    pub prompt: String,
    pub actor_id: String,
    pub work_id: String,
    pub assignment: String,
}
