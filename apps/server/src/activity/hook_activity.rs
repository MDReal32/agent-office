use serde::Deserialize;

use super::activity_source::ActivitySource;
use super::check_activity_name::check_activity_name;
use super::check_activity_source::check_activity_source as check_source;
use super::check_activity_text::check_activity_text;
use super::check_agent_type::check_agent_type;
use super::check_tool_input::check_tool_input;
use super::prompt_submitted::PromptSubmitted;
use super::subagent_stopped::SubagentStopped;
use super::tool_used::ToolUsed;
use super::turn_stopped::TurnStopped;
use crate::messages::constants::MAX_MESSAGE_IMAGES;
use crate::validation::validate::Validate;

/// The fields of a Claude Code hook's input the office reads, as `agent-office hook` trims them, told
/// apart by `hook_event_name`. Anything else in the input is dropped.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "hook_event_name")]
pub enum HookActivity {
    #[serde(rename = "UserPromptSubmit")]
    PromptSubmitted(PromptSubmitted),
    #[serde(rename = "PreToolUse")]
    ToolUsed(Box<ToolUsed>),
    #[serde(rename = "SubagentStop")]
    SubagentStopped(SubagentStopped),
    #[serde(rename = "Stop")]
    TurnStopped(TurnStopped),
    #[serde(rename = "StopFailure")]
    TurnFailed(ActivitySource),
    #[serde(rename = "Interrupt")]
    TurnInterrupted(ActivitySource),
    #[serde(rename = "SessionEnd")]
    SessionEnded(ActivitySource),
}

impl HookActivity {
    pub fn session_id(&self) -> &str {
        match self {
            Self::PromptSubmitted(prompt) => &prompt.source.session_id,
            Self::ToolUsed(tool) => &tool.source.session_id,
            Self::SubagentStopped(stopped) => &stopped.session_id,
            Self::TurnStopped(turn) => &turn.source.session_id,
            Self::TurnFailed(source) | Self::TurnInterrupted(source) | Self::SessionEnded(source) => &source.session_id,
        }
    }
}

impl Validate for HookActivity {
    fn validate(&self) -> Result<(), String> {
        match self {
            Self::PromptSubmitted(prompt) => {
                check_source(&prompt.source)?;
                prompt
                    .prompt_id
                    .as_deref()
                    .map_or(Ok(()), |id| check_activity_name("prompt_id", id))?;
                check_activity_text("prompt", Some(&prompt.prompt))?;
                let images = prompt.prompt_images.as_deref().unwrap_or_default();
                if images.len() > MAX_MESSAGE_IMAGES {
                    return Err(format!("prompt_images: must be at most {MAX_MESSAGE_IMAGES}"));
                }
                images.iter().try_for_each(Validate::validate)
            }
            Self::ToolUsed(tool) => {
                check_source(&tool.source)?;
                check_activity_name("tool_name", &tool.tool_name)?;
                check_activity_name("tool_use_id", &tool.tool_use_id)?;
                tool.assistant_message_id
                    .as_deref()
                    .map_or(Ok(()), |id| check_activity_name("assistant_message_id", id))?;
                check_activity_text("assistant_text", tool.assistant_text.as_deref())?;
                tool.tool_input.as_ref().map_or(Ok(()), check_tool_input)
            }
            Self::SubagentStopped(stopped) => {
                check_activity_name("session_id", &stopped.session_id)?;
                check_activity_name("agent_id", &stopped.agent_id)?;
                if !stopped.agent_type.is_empty() {
                    check_agent_type("agent_type", &stopped.agent_type)?;
                }
                check_activity_text("last_assistant_message", stopped.last_assistant_message.as_deref())
            }
            Self::TurnStopped(turn) => {
                check_source(&turn.source)?;
                check_activity_text("last_assistant_message", turn.last_assistant_message.as_deref())
            }
            Self::TurnFailed(source) | Self::TurnInterrupted(source) | Self::SessionEnded(source) => {
                check_source(source)
            }
        }
    }
}
