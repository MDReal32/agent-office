use std::sync::Arc;

use futures_util::future::BoxFuture;
use serde_json::Value;

use crate::claude::claude_host::ClaudeHost;
use crate::claude::tool_use_decision::ToolUseDecision;
use crate::claude::tool_use_request::ToolUseRequest;
use crate::mcp::answer_mcp_message::answer_mcp_message;
use crate::mcp::mcp_server::McpServer;
use crate::roster::office_tools_server::OfficeToolsServer;

/// Answers one of the office's sessions: `approval` decides what it may do, and `office_tools` gives
/// it the office's own tools.
pub struct SessionHost {
    pub approval: Arc<dyn ClaudeHost>,
    pub office_tools: OfficeToolsServer,
}

impl ClaudeHost for SessionHost {
    fn decide_tool_use(&self, request: ToolUseRequest) -> BoxFuture<'static, ToolUseDecision> {
        self.approval.decide_tool_use(request)
    }

    fn answer_mcp_message(&self, server_name: &str, message: &Value) -> Result<Value, String> {
        if server_name != self.office_tools.name() {
            return self.approval.answer_mcp_message(server_name, message);
        }

        Ok(answer_mcp_message(&self.office_tools, message))
    }
}
