use futures_util::future::BoxFuture;

use super::claude_host::ClaudeHost;
use super::constants::ONE_OFF_DENIAL;
use super::tool_use_decision::ToolUseDecision;
use super::tool_use_request::ToolUseRequest;

/// Answers a one-off session, which may use only the tools it was started with.
#[derive(Debug, Clone, Copy)]
pub struct OneOffHost;

impl ClaudeHost for OneOffHost {
    fn decide_tool_use(&self, _request: ToolUseRequest) -> BoxFuture<'static, ToolUseDecision> {
        Box::pin(async {
            ToolUseDecision::Deny {
                message: ONE_OFF_DENIAL.to_owned(),
            }
        })
    }
}
