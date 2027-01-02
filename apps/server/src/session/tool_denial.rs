use std::sync::Arc;

use futures_util::future::BoxFuture;

use super::constants::READ_ONLY_DENIAL;
use super::task_registry::TaskRegistry;
use crate::claude::claude_host::ClaudeHost;
use crate::claude::tool_use_decision::ToolUseDecision;
use crate::claude::tool_use_request::ToolUseRequest;
use crate::events::office_event::OfficeEvent;
use crate::events::office_event_bus::OfficeEventBus;

// TODO: ask the founders through the page instead of denying, once the office has its approvals panel.
/// Denies every tool call that needs a person's OK, and shows who asked: the session's lead, or the
/// subagent whose task asked.
pub struct ToolDenial {
    pub events: Arc<OfficeEventBus>,
    pub tasks: Arc<TaskRegistry>,
    pub lead_id: String,
}

impl ClaudeHost for ToolDenial {
    fn decide_tool_use(&self, request: ToolUseRequest) -> BoxFuture<'static, ToolUseDecision> {
        let actor_id = match &request.agent_id {
            Some(task_id) => self.tasks.occupant_of_task(task_id),
            None => Some(self.lead_id.clone()),
        };
        self.events.publish(OfficeEvent::PermissionDenied {
            actor_id,
            tool: request.tool_name,
        });

        Box::pin(async {
            ToolUseDecision::Deny {
                message: READ_ONLY_DENIAL.to_owned(),
            }
        })
    }
}
