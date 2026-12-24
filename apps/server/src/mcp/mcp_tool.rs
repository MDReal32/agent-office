use serde::Serialize;
use serde_json::Value;

/// A tool as an MCP server lists it. `input_schema` is a JSON Schema of draft-07.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpTool {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}
