use std::sync::Arc;

use serde_json::{Value, json};
use tokio::sync::mpsc;

use super::claude_host::ClaudeHost;
use super::constants::{CAN_USE_TOOL, CONTROL_RESPONSE, MCP_MESSAGE};
use super::tool_use_request::ToolUseRequest;

/// Answers one request Claude Code sent, on stdin, if the session is still open by then. A request
/// the office can't answer is refused, so Claude Code doesn't wait for it.
pub async fn answer_control_request(
    request_id: String,
    request: Value,
    host: Arc<dyn ClaudeHost>,
    input: mpsc::WeakUnboundedSender<String>,
) {
    let subtype = request["subtype"].as_str().unwrap_or_default().to_owned();
    let outcome = match subtype.as_str() {
        CAN_USE_TOOL => match serde_json::from_value::<ToolUseRequest>(request) {
            Ok(tool_use) => {
                serde_json::to_value(host.decide_tool_use(tool_use).await).map_err(|error| error.to_string())
            }
            Err(error) => Err(format!("the tool-use request could not be read: {error}")),
        },
        MCP_MESSAGE => host
            .answer_mcp_message(request["server_name"].as_str().unwrap_or_default(), &request["message"])
            .await
            .map(|answer| json!({ "mcp_response": answer })),
        _ => Err(format!("the office does not answer {subtype} requests")),
    };
    let response = match outcome {
        Ok(answer) => json!({ "subtype": "success", "request_id": request_id, "response": answer }),
        Err(error) => {
            tracing::warn!(request_id, subtype, error, "refused a request from Claude Code");
            json!({ "subtype": "error", "request_id": request_id, "error": error })
        }
    };
    let Some(input) = input.upgrade() else {
        return;
    };
    let line = json!({ "type": CONTROL_RESPONSE, "response": response });
    if input.send(line.to_string()).is_err() {
        tracing::debug!(request_id, "the session closed before its request was answered");
    }
}
