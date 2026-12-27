/// Waits for the terminal this runs in to be closed.
pub async fn wait_for_hangup() {
    #[cfg(unix)]
    match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::hangup()) {
        Ok(mut signal) => {
            signal.recv().await;
            return;
        }
        Err(error) => tracing::warn!(%error, "couldn't listen for the terminal closing"),
    }

    std::future::pending().await
}
