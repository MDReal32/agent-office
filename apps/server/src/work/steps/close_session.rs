use crate::claude::constants::SESSION_CLOSE_GRACE;
use crate::claude::session_connection::SessionConnection;

/// Lets a session go and waits until its Claude Code has ended, so nothing writes in its folder any
/// more. One that doesn't end by itself is stopped.
pub async fn close_session(connection: SessionConnection) {
    let SessionConnection { session, mut messages } = connection;
    drop(session);
    let ended = tokio::time::timeout(SESSION_CLOSE_GRACE, async { while messages.recv().await.is_some() {} }).await;
    if ended.is_err() {
        drop(messages);
        tokio::time::sleep(SESSION_CLOSE_GRACE + SESSION_CLOSE_GRACE / 5).await;
    }
}
