use std::fmt;
use std::sync::Arc;

use futures_util::future::BoxFuture;

use super::claude_error::ClaudeError;
use super::claude_host::ClaudeHost;
use super::claude_session_options::ClaudeSessionOptions;
use super::session_connection::SessionConnection;

type StartSession = dyn Fn(ClaudeSessionOptions, Arc<dyn ClaudeHost>) -> BoxFuture<'static, Result<SessionConnection, ClaudeError>>
    + Send
    + Sync;

/// Starts sessions: Claude Code's process when the office runs, a stand-in in the tests.
#[derive(Clone)]
pub struct ClaudeStarter {
    start: Arc<StartSession>,
}

impl ClaudeStarter {
    pub fn new(
        start: impl Fn(
            ClaudeSessionOptions,
            Arc<dyn ClaudeHost>,
        ) -> BoxFuture<'static, Result<SessionConnection, ClaudeError>>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        Self { start: Arc::new(start) }
    }

    pub fn start(
        &self,
        options: ClaudeSessionOptions,
        host: Arc<dyn ClaudeHost>,
    ) -> BoxFuture<'static, Result<SessionConnection, ClaudeError>> {
        (self.start)(options, host)
    }
}

impl fmt::Debug for ClaudeStarter {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ClaudeStarter")
    }
}
