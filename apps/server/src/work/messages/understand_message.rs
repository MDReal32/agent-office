use super::constants::UNDERSTANDING_TIMEOUT;
use super::describe_status::describe_status;
use super::owner_command::OwnerCommand;
use super::understood_message::UnderstoodMessage;
use crate::claude::ask_claude::ask_claude;
use crate::claude::claude_session_options::ClaudeSessionOptions;
use crate::work::flow::step_error::StepError;
use crate::work::service::work_service::WorkService;

const ROLE: &str = "You read the messages that the owner of a software company sends to their agent office, which builds, reviews, tests and prepares releases by itself. You only say what a message asks for; the office does it. The owner may write in any language, in a hurry and with typing mistakes.";

const KINDS: &str = "- new_task: something to build, change or fix. Put it in `text` in the owner's own words, whole.
- rule: a correction or a taste that must hold from now on, such as “the buttons are never purple”. Put it in `text` as a rule.
- status, pause, resume, cancel: as the words say. Set `feature` when it is about one feature, and 0 when it is about the whole office. Cancel is for one feature.
- first, usual, last: a feature's place in the queue.
- question: anything the state below answers. Put a short answer in `reply`, the way a teammate texts a friend: simple English, the bottom line first. Take it from the state alone, and say so when it isn't there.
- only_the_owner: merging to the main branch, releasing to production, deleting data, or giving permissions or credentials.
- unclear: when none fits.
A new task wins over a question or a rule when both fit. `project` is one of the names below, or empty when the message doesn't tell.";

/// Has a model say what a message asks for, when that isn't plain.
pub async fn understand_message(work: &WorkService, text: &str) -> Result<OwnerCommand, StepError> {
    let tools = &work.tools;
    let projects: Vec<String> = tools
        .config
        .projects
        .iter()
        .map(|(name, config)| {
            if config.also_called.is_empty() {
                return format!("- {name}");
            }
            format!("- {name}, also called {}", config.also_called.join(", "))
        })
        .collect();
    let prompt = format!(
        "Say what this message asks for.\n\n<message>\n{text}\n</message>\n\n# Kinds\n\n{KINDS}\n\n# Projects\n\n{}\n\n# The office's state\n\n{}",
        projects.join("\n"),
        describe_status(work)?
    );
    let options = ClaudeSessionOptions {
        cwd: tools.workspace_root.to_path_buf(),
        environment: tools.agent_environment.as_ref().clone(),
        model: Some(tools.config.model.clone()),
        backup_model: tools.config.backup_model.clone(),
        tools: Some(Vec::new()),
        system_prompt: Some(ROLE.to_owned()),
        output_schema: Some(UnderstoodMessage::schema()),
        ..ClaudeSessionOptions::default()
    };
    let answer = ask_claude(&tools.claude, options, &prompt, UNDERSTANDING_TIMEOUT)
        .await
        .map_err(StepError::Unavailable)?;

    serde_json::from_value::<UnderstoodMessage>(answer)
        .map(UnderstoodMessage::into_command)
        .map_err(|error| StepError::Unavailable(error.to_string()))
}
