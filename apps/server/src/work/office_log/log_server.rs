use std::sync::Arc;

use futures_util::FutureExt;
use futures_util::future::BoxFuture;
use serde_json::Value;

use super::constants::{LOG_SERVER, READ_LOG};
use super::describe_log_tool::describe_log_tool;
use super::log_scope::LogScope;
use super::read_office_log::read_office_log;
use crate::mcp::mcp_server::McpServer;
use crate::mcp::mcp_tool::McpTool;
use crate::mcp::mcp_tool_result::McpToolResult;
use crate::validation::read_checked::read_checked;
use crate::work::flow::work_tools::WorkTools;

/// Lets an agent people talk with read the office's log.
#[derive(Debug)]
pub struct LogServer {
    pub tools: Arc<WorkTools>,
    pub scope: LogScope,
}

impl LogServer {
    fn answer(&self, name: &str, arguments: Value) -> Result<String, String> {
        if name != READ_LOG {
            return Err(format!("The log has no tool called {name}."));
        }

        read_office_log(&self.tools, &self.scope, &read_checked(arguments)?)
    }
}

impl McpServer for LogServer {
    fn name(&self) -> &str {
        LOG_SERVER
    }

    fn tools(&self) -> Vec<McpTool> {
        vec![describe_log_tool()]
    }

    fn call_tool<'a>(&'a self, name: &'a str, arguments: Value) -> BoxFuture<'a, McpToolResult> {
        async move {
            match self.answer(name, arguments) {
                Ok(text) => McpToolResult::done(text),
                Err(problem) => McpToolResult::failed(problem),
            }
        }
        .boxed()
    }
}
