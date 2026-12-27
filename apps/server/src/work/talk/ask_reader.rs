use std::sync::Arc;

use serde_json::Value;

use super::constants::REPLY_TIMEOUT;
use super::reading_task::ReadingTask;
use crate::claude::ask_claude_through::ask_claude_through;
use crate::claude::claude_session_options::ClaudeSessionOptions;
use crate::work::flow::build_step_environment::build_step_environment;
use crate::work::flow::work_tools::WorkTools;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::steps::step_access::StepAccess;
use crate::work::steps::step_host::StepHost;
use crate::work::steps::write_scope::WriteScope;

/// Asks an agent that may read its folder and do nothing else, and answers what it says in the form it
/// was asked for.
pub async fn ask_reader(tools: &WorkTools, repository: &ProjectRepository, task: ReadingTask) -> Result<Value, String> {
    let options = ClaudeSessionOptions {
        cwd: task.folder.clone(),
        environment: build_step_environment(
            &tools.agent_environment,
            &repository.config.environment,
            &repository.folder.join("caches"),
        ),
        model: Some(task.agent.model),
        backup_model: task.agent.backup_model,
        effort: Some(task.agent.effort),
        tools: Some(task.allowed.iter().map(|&tool| tool.to_owned()).collect()),
        append_system_prompt: task.instructions,
        output_schema: Some(task.schema),
        ..ClaudeSessionOptions::default()
    };
    let access = StepAccess {
        evidence: task.folder.clone(),
        clone: task.folder,
        writes: WriteScope::Nothing,
        domains: Vec::new(),
        sites: Vec::new(),
    };
    let host = Arc::new(StepHost::new(access, None));

    let mut cost_usd = 0.0;
    let answer = ask_claude_through(&tools.claude, options, host, &task.prompt, REPLY_TIMEOUT, |so_far| {
        cost_usd = so_far;
    })
    .await;
    tools.note_cost(&repository.name, cost_usd);

    answer
}
