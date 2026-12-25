use std::sync::Arc;

use futures_util::FutureExt;
use futures_util::future::BoxFuture;
use serde_json::Value;

use crate::claude::claude_host::ClaudeHost;
use crate::claude::tool_use_decision::ToolUseDecision;
use crate::claude::tool_use_request::ToolUseRequest;
use crate::mcp::answer_mcp_message::answer_mcp_message;
use crate::mcp::mcp_server::McpServer;

/// Answers one of the office's sessions: `approval` decides what it may do, and `servers` give it the
/// office's own tools, which need nobody's approval.
pub struct SessionHost {
    pub approval: Arc<dyn ClaudeHost>,
    pub servers: Vec<Arc<dyn McpServer>>,
}

impl SessionHost {
    pub fn server_names(&self) -> Vec<String> {
        self.servers.iter().map(|server| server.name().to_owned()).collect()
    }

    /// The names Claude Code gives the servers' tools.
    pub fn tool_names(&self) -> Vec<String> {
        self.servers
            .iter()
            .flat_map(|server| {
                server
                    .tools()
                    .into_iter()
                    .map(|tool| format!("mcp__{}__{}", server.name(), tool.name))
            })
            .collect()
    }
}

impl ClaudeHost for SessionHost {
    fn decide_tool_use(&self, request: ToolUseRequest) -> BoxFuture<'static, ToolUseDecision> {
        self.approval.decide_tool_use(request)
    }

    fn answer_mcp_message<'a>(
        &'a self,
        server_name: &'a str,
        message: &'a Value,
    ) -> BoxFuture<'a, Result<Value, String>> {
        let Some(server) = self.servers.iter().find(|server| server.name() == server_name) else {
            return self.approval.answer_mcp_message(server_name, message);
        };

        async move { Ok(answer_mcp_message(server.as_ref(), message).await) }.boxed()
    }
}
