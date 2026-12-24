use serde_json::Value;

use super::mcp_tool::McpTool;
use super::mcp_tool_result::McpToolResult;

/// Tools the office offers a session. Claude Code names each `mcp__<server>__<tool>`.
pub trait McpServer: Send + Sync {
    fn name(&self) -> &str;

    fn tools(&self) -> Vec<McpTool>;

    fn call_tool(&self, name: &str, arguments: Value) -> McpToolResult;
}
