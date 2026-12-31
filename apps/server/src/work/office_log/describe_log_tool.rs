use serde_json::json;

use super::constants::{READ_LOG, READ_LOG_DESCRIPTION};
use crate::mcp::mcp_tool::McpTool;

pub fn describe_log_tool() -> McpTool {
    McpTool {
        name: READ_LOG.to_owned(),
        description: READ_LOG_DESCRIPTION.to_owned(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "search": {
                    "type": "string",
                    "description": "Words an entry must have, all of them. Leave it out for the newest problems."
                },
                "everything": {
                    "type": "boolean",
                    "description": "Whether to read also what went well, and not only warnings and errors."
                }
            },
            "additionalProperties": false
        }),
    }
}
