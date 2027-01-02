//! The MCP servers the office runs itself and serves to its Claude Code sessions, over the same
//! stdin and stdout as the rest of a session.

pub mod answer_mcp_message;
pub mod constants;
pub mod mcp_server;
pub mod mcp_tool;
pub mod mcp_tool_result;
