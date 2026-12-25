use serde_json::{Value, json};

use super::constants::{JSON_RPC_VERSION, MCP_SERVER_VERSION, METHOD_NOT_FOUND_CODE};
use super::mcp_server::McpServer;

/// The server's answer to one JSON-RPC message. A notification needs none, but Claude Code waits for
/// an answer to every message, so it gets the empty one the Agent SDK gives.
pub async fn answer_mcp_message(server: &dyn McpServer, message: &Value) -> Value {
    let Some(id) = message.get("id") else {
        return json!({ "jsonrpc": JSON_RPC_VERSION, "result": {}, "id": 0 });
    };
    let params = &message["params"];
    let result = match message["method"].as_str() {
        Some("initialize") => json!({
            "protocolVersion": params["protocolVersion"],
            "capabilities": { "tools": {} },
            "serverInfo": { "name": server.name(), "version": MCP_SERVER_VERSION },
        }),
        Some("ping") => json!({}),
        Some("tools/list") => json!({ "tools": server.tools() }),
        Some("tools/call") => server
            .call_tool(params["name"].as_str().unwrap_or_default(), params["arguments"].clone())
            .await
            .to_json(),
        _ => {
            return json!({
                "jsonrpc": JSON_RPC_VERSION,
                "id": id,
                "error": { "code": METHOD_NOT_FOUND_CODE, "message": "Method not found" },
            });
        }
    };

    json!({ "jsonrpc": JSON_RPC_VERSION, "id": id, "result": result })
}

#[cfg(test)]
mod tests {
    use futures_util::FutureExt;
    use futures_util::future::BoxFuture;
    use serde_json::{Value, json};

    use super::answer_mcp_message;
    use crate::mcp::mcp_server::McpServer;
    use crate::mcp::mcp_tool::McpTool;
    use crate::mcp::mcp_tool_result::McpToolResult;

    #[derive(Debug)]
    struct EchoServer;

    impl McpServer for EchoServer {
        fn name(&self) -> &str {
            "echo"
        }

        fn tools(&self) -> Vec<McpTool> {
            vec![McpTool {
                name: "echo".to_owned(),
                description: "Says it again.".to_owned(),
                input_schema: json!({ "type": "object" }),
            }]
        }

        fn call_tool<'a>(&'a self, name: &'a str, arguments: Value) -> BoxFuture<'a, McpToolResult> {
            let result = match name {
                "echo" => McpToolResult::done(arguments["text"].as_str().unwrap_or_default()),
                _ => McpToolResult::failed("no such tool"),
            };

            async move { result }.boxed()
        }
    }

    fn ask(method: &str, params: Value) -> Value {
        answer_mcp_message(
            &EchoServer,
            &json!({ "jsonrpc": "2.0", "id": 3, "method": method, "params": params }),
        )
        .now_or_never()
        .unwrap()
    }

    #[test]
    fn introduces_itself_in_the_protocol_version_it_is_asked_in() {
        let answer = ask("initialize", json!({ "protocolVersion": "2025-11-25" }));

        assert_eq!(answer["id"], 3);
        assert_eq!(answer["result"]["protocolVersion"], "2025-11-25");
        assert_eq!(answer["result"]["serverInfo"]["name"], "echo");
    }

    #[test]
    fn lists_its_tools_and_answers_a_call() {
        assert_eq!(
            ask("tools/list", json!({}))["result"],
            json!({
                "tools": [
                    { "name": "echo", "description": "Says it again.", "inputSchema": { "type": "object" } }
                ]
            })
        );
        assert_eq!(
            ask("tools/call", json!({ "name": "echo", "arguments": { "text": "Hi" } }))["result"],
            json!({ "content": [{ "type": "text", "text": "Hi" }], "isError": false })
        );
        assert_eq!(ask("tools/call", json!({ "name": "other" }))["result"]["isError"], true);
    }

    #[test]
    fn answers_a_notification_with_an_empty_result_and_an_unknown_method_with_an_error() {
        let notification = json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });

        assert_eq!(
            answer_mcp_message(&EchoServer, &notification).now_or_never().unwrap(),
            json!({ "jsonrpc": "2.0", "result": {}, "id": 0 })
        );
        assert_eq!(ask("resources/list", json!({}))["error"]["code"], -32601);
    }
}
