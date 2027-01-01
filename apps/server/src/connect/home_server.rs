use std::sync::Arc;

use futures_util::FutureExt;
use futures_util::future::BoxFuture;
use serde_json::{Value, json};

use super::constants::{
    CONNECT_REPOSITORY, DISCONNECT_REPOSITORY, HOME_SERVER, ONLY_THE_OWNER_CONNECTS, ONLY_THE_OWNER_DISCONNECTS,
};
use super::repository_connector_service::RepositoryConnectorService;
use super::repository_disconnector_service::RepositoryDisconnectorService;
use super::repository_input::RepositoryInput;
use crate::mcp::mcp_server::McpServer;
use crate::mcp::mcp_tool::McpTool;
use crate::mcp::mcp_tool_result::McpToolResult;
use crate::session::coordinator_turns::CoordinatorTurns;
use crate::validation::read_checked::read_checked;

/// Lets the coordinator who talks with the owner find a repository to connect, and name one to disconnect.
/// It changes nothing itself: the owner does, in the window it opens on the page.
#[derive(Debug)]
pub struct HomeServer {
    pub connector: Arc<RepositoryConnectorService>,
    pub disconnector: Arc<RepositoryDisconnectorService>,
    pub turns: Arc<CoordinatorTurns>,
}

impl HomeServer {
    async fn answer(&self, name: &str, arguments: Value) -> Result<String, String> {
        match name {
            CONNECT_REPOSITORY => self.connect(arguments).await,
            DISCONNECT_REPOSITORY => self.disconnect(arguments),
            _ => Err(format!("The office has no tool called {name}.")),
        }
    }

    async fn connect(&self, arguments: Value) -> Result<String, String> {
        if !self.turns.is_with_owner() {
            return Err(ONLY_THE_OWNER_CONNECTS.to_owned());
        }
        let input: RepositoryInput = read_checked(arguments)?;

        match self.connector.ask(&input.repository).await {
            Ok(connection) => Ok(format!(
                "Found {}. A window on the office page now asks the owner whether it is the right one. Nothing is connected before they press the button there, and then it takes effect at once, without a restart. The office tells them when it is done, so don't say it is.",
                connection.github
            )),
            Err(problem) => Err(problem.to_string()),
        }
    }

    fn disconnect(&self, arguments: Value) -> Result<String, String> {
        if !self.turns.is_with_owner() {
            return Err(ONLY_THE_OWNER_DISCONNECTS.to_owned());
        }
        let input: RepositoryInput = read_checked(arguments)?;

        match self.disconnector.ask(&input.repository) {
            Ok(disconnection) => Ok(format!(
                "A window on the office page now asks the owner whether {} really leaves this office. Nothing changes before they say yes there, and nothing is deleted then: its folder is kept. The office tells them when it is out, so don't say it is.",
                disconnection.name
            )),
            Err(problem) => Err(problem.to_string()),
        }
    }
}

impl McpServer for HomeServer {
    fn name(&self) -> &str {
        HOME_SERVER
    }

    fn tools(&self) -> Vec<McpTool> {
        vec![
            McpTool {
                name: CONNECT_REPOSITORY.to_owned(),
                description: "Finds a repository on the owner's GitHub and opens a window on the office page that asks them whether to connect it to this office. Only for the owner.".to_owned(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "repository": {
                            "type": "string",
                            "description": "Its name as the owner wrote it, its owner/name, or its address."
                        }
                    },
                    "required": ["repository"],
                    "additionalProperties": false
                }),
            },
            McpTool {
                name: DISCONNECT_REPOSITORY.to_owned(),
                description: "Opens a window on the office page that asks the owner whether a repository of this office leaves it. Their yes there takes it out and deletes nothing. Only for the owner.".to_owned(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "repository": {
                            "type": "string",
                            "description": "Its name in this office, as the owner wrote it."
                        }
                    },
                    "required": ["repository"],
                    "additionalProperties": false
                }),
            },
        ]
    }

    fn call_tool<'a>(&'a self, name: &'a str, arguments: Value) -> BoxFuture<'a, McpToolResult> {
        async move {
            match self.answer(name, arguments).await {
                Ok(text) => McpToolResult::done(text),
                Err(problem) => McpToolResult::failed(problem),
            }
        }
        .boxed()
    }
}
