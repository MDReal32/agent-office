use futures_util::FutureExt;
use futures_util::future::BoxFuture;
use serde_json::Value;

use super::tool_use_decision::ToolUseDecision;
use super::tool_use_request::ToolUseRequest;

/// What answers the requests a Claude Code session sends back while it works.
pub trait ClaudeHost: Send + Sync {
    fn decide_tool_use(&self, request: ToolUseRequest) -> BoxFuture<'static, ToolUseDecision>;

    /// Answers a JSON-RPC message to one of the MCP servers the session was started with, or says
    /// why there is no such server.
    fn answer_mcp_message<'a>(
        &'a self,
        server_name: &'a str,
        _message: &'a Value,
    ) -> BoxFuture<'a, Result<Value, String>> {
        async move { Err(format!("the session has no MCP server called {server_name}")) }.boxed()
    }
}
