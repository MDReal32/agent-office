use tokio::sync::watch;

/// Waits until the office says it is closing, or is gone.
pub async fn wait_until_closing(closing: &mut watch::Receiver<bool>) {
    drop(closing.wait_for(|is_closing| *is_closing).await);
}
