use std::path::Path;
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

use tokio::process::Command;
use tokio::sync::mpsc;

use super::agent_session::AgentSession;
use super::build_claude_args::build_claude_args;
use super::build_initialize_request::build_initialize_request;
use super::claude_error::ClaudeError;
use super::claude_host::ClaudeHost;
use super::claude_process_session::ClaudeProcessSession;
use super::claude_session_options::ClaudeSessionOptions;
use super::log_claude_errors::log_claude_errors;
use super::pending_control_requests::PendingControlRequests;
use super::read_claude_output::read_claude_output;
use super::session_connection::SessionConnection;
use super::write_claude_input::write_claude_input;

/// Starts Claude Code with only the environment `options` give it and initializes the session. The
/// process is killed if the office drops it while it still runs.
pub async fn start_claude_process(
    executable: &Path,
    options: ClaudeSessionOptions,
    host: Arc<dyn ClaudeHost>,
) -> Result<SessionConnection, ClaudeError> {
    let mut child = Command::new(executable)
        .args(build_claude_args(&options))
        .current_dir(&options.cwd)
        .env_clear()
        .envs(&options.environment)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(ClaudeError::Spawn)?;
    let (Some(stdin), Some(stdout), Some(stderr)) = (child.stdin.take(), child.stdout.take(), child.stderr.take())
    else {
        return Err(ClaudeError::Closed);
    };
    let (input, input_lines) = mpsc::unbounded_channel();
    let (messages, received) = mpsc::unbounded_channel();
    let pending = Arc::new(PendingControlRequests::default());
    tokio::spawn(write_claude_input(stdin, input_lines));
    tokio::spawn(log_claude_errors(stderr));
    tokio::spawn(read_claude_output(
        stdout,
        child,
        host,
        input.downgrade(),
        pending.clone(),
        messages,
    ));
    let session = ClaudeProcessSession {
        input,
        pending,
        next_request_id: AtomicU64::new(1),
    };
    session.request(build_initialize_request(&options)).await?;

    Ok(SessionConnection {
        session: Arc::new(session),
        messages: received,
    })
}
