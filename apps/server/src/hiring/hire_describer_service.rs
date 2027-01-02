use std::path::PathBuf;
use std::sync::Arc;

use super::build_hire_prompt::build_hire_prompt;
use super::constants::{
    HIRE_DESCRIPTION_MAX_TURNS, HIRE_DESCRIPTION_MODEL, HIRE_DESCRIPTION_TASK, HIRE_DESCRIPTION_TIMEOUT,
    HIRE_DESCRIPTION_TOOLS,
};
use super::exceptions::hire_failed::hire_failed;
use super::hire_change::HireChange;
use super::hire_description::HireDescription;
use super::hire_description_schema::hire_description_schema;
use crate::claude::ask_claude::ask_claude;
use crate::claude::claude_session_options::ClaudeSessionOptions;
use crate::claude::claude_starter::ClaudeStarter;
use crate::exceptions::http_exception::HttpException;
use crate::roster::agent_files_service::AgentFilesService;
use crate::roster::constants::HR_AGENT_ID;
use crate::roster::exceptions::agent_not_found::agent_not_found;
use crate::session::constants::PROJECT_SETTING_SOURCE;
use crate::settings::environment::Environment;
use crate::validation::read_checked::read_checked;

/// Asks HR for a hire's branch name, commit message, pull request and announcement, written to the
/// workspace's own rules. A workspace without HR, or a branch named like the base one, is refused.
#[derive(Debug)]
pub struct HireDescriberService {
    pub workspace_root: Arc<PathBuf>,
    pub agent_environment: Arc<Environment>,
    pub claude: ClaudeStarter,
    pub agent_files: Arc<AgentFilesService>,
}

impl HireDescriberService {
    /// HR writes as herself, with her agent file's instructions, and with the workspace's project
    /// settings so she follows its rules. She may only read. She isn't run as her agent, since an
    /// agent's tools would leave out the one that gives the structured output.
    pub async fn describe(&self, change: &HireChange, base_branch: &str) -> Result<HireDescription, HttpException> {
        let hr = self
            .agent_files
            .list()?
            .into_iter()
            .find(|agent| agent.id == HR_AGENT_ID)
            .ok_or_else(|| agent_not_found(HR_AGENT_ID))?;
        let tools = HIRE_DESCRIPTION_TOOLS.map(str::to_owned).to_vec();
        let options = ClaudeSessionOptions {
            cwd: self.workspace_root.to_path_buf(),
            environment: self.agent_environment.as_ref().clone(),
            setting_sources: vec![PROJECT_SETTING_SOURCE.to_owned()],
            append_system_prompt: hr.instructions,
            tools: Some(tools.clone()),
            allowed_tools: tools,
            model: Some(HIRE_DESCRIPTION_MODEL.to_owned()),
            max_turns: Some(HIRE_DESCRIPTION_MAX_TURNS),
            output_schema: Some(hire_description_schema()),
            ..ClaudeSessionOptions::default()
        };
        let prompt = format!("{HIRE_DESCRIPTION_TASK}\n\n{}", build_hire_prompt(change, base_branch));
        let description: HireDescription = ask_claude(&self.claude, options, &prompt, HIRE_DESCRIPTION_TIMEOUT)
            .await
            .and_then(read_checked)
            .map_err(hire_failed)?;
        if description.branch == base_branch {
            return Err(hire_failed(format!(
                "HR named the base branch, {base_branch}, as the new one"
            )));
        }

        Ok(description.trimmed())
    }
}
