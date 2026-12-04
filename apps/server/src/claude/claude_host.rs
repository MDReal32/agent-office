use futures_util::future::BoxFuture;

use super::tool_use_decision::ToolUseDecision;
use super::tool_use_request::ToolUseRequest;

/// What answers the requests a Claude Code session sends back while it works.
pub trait ClaudeHost: Send + Sync {
    fn decide_tool_use(&self, request: ToolUseRequest) -> BoxFuture<'static, ToolUseDecision>;
}
