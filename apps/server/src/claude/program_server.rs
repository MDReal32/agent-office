use serde::Serialize;

/// An MCP server that is a program Claude Code starts, as its configuration names one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProgramServer {
    pub command: String,
    pub args: Vec<String>,
}
